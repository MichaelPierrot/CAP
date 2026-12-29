// Validation sur Mac uniquement, dans une fenêtre invisible et sans stockage persistant.
import AppKit
import WebKit
import Foundation

guard let cible = readLine(), let url = URL(string: cible),
      cible.range(of: #"^http:[/]{2}127[.]0[.]0[.]1:[0-9]{1,5}/#[0-9a-zA-Z_-]{32}$"#,
                  options: .regularExpression) != nil else { exit(1) }
let app = NSApplication.shared
app.setActivationPolicy(.prohibited)
let config = WKWebViewConfiguration()
config.websiteDataStore = .nonPersistent()
config.preferences.inactiveSchedulingPolicy = .none
let largeur = Int(ProcessInfo.processInfo.environment["CAP_LARGEUR_TEST"] ?? "") ?? 390
guard (320...1024).contains(largeur) else { exit(1) }
let web = WKWebView(frame: CGRect(x: 0, y: 0, width: largeur, height: 844), configuration: config)
let fenetre = NSWindow(contentRect: web.frame, styleMask: .borderless, backing: .buffered, defer: false)
fenetre.contentView = web

func envoyer(_ valeur: String) {
    FileHandle.standardOutput.write(Data((valeur+"\n").utf8))
}
func echec(_ etape: Int) -> Never {
    envoyer("Échec étape " + String(etape))
    exit(2)
}
func capture(_ nom: String, _ suite: @escaping () -> Void) {
    guard CommandLine.arguments.count == 2 else { suite(); return }
    let sortie = URL(fileURLWithPath: CommandLine.arguments[1], isDirectory: true)
    web.takeSnapshot(with: nil) { image, _ in
        guard let data = image?.tiffRepresentation, let rep = NSBitmapImageRep(data: data),
              let png = rep.representation(using: .png, properties: [:]) else { echec(90) }
        do { try png.write(to: sortie.appendingPathComponent(nom + ".png"), options: .withoutOverwriting) }
        catch { echec(91) }
        suite()
    }
}
let prelude = """
const el = id=>document.getElementById(id)
const clic = id=>el(id).click()
const visible = id=>!!el(id)?.getClientRects().length
const tient = ()=>document.documentElement.scrollWidth <= window.innerWidth+1
"""
// Attendre chaque état observable avant de déclencher l'action suivante.
let parcours: [(String,String,String)] = [
    ("visible('suite') && !location.hash && tient()","clic('suite')",""),
    ("el('numero').textContent.length===6","window.compare=el('numero').textContent;window.dispatchEvent(new Event('pagehide'))",""),
    ("visible('suite') && !el('numero').textContent","clic('suite')",""),
    ("el('numero').textContent===window.compare","return el('numero').textContent","accord"),
    ("visible('sommaire') && !visible('options') && el('liste').children.length===4 && tient()","","Sommaire"),
    ("visible('sommaire')","clic('theme')",""),
    ("el('theme').getAttribute('aria-pressed')==='true' && tient()","","Sombre"),
    ("visible('menu')","clic('menu');clic('attentes')",""),
    ("el('liste').children.length===1 && !visible('options')","el('liste').firstElementChild.click()",""),
    ("visible('fiche') && tient()","","Decision"),
    ("visible('choix')","el('choix').firstElementChild.click();el('choix').lastElementChild.click()",""),
    ("el('revision').textContent==='Version 1'","const original=window.fetch;window.envois=0;window.fetch=async (chemin,opts)=>{const rep=await original(chemin,opts);if(chemin==='/agir' && ++window.envois===1){await rep.json();throw Error('Retour perdu')}return rep};el('choix').firstElementChild.click();el('choix').firstElementChild.click()",""),
    ("visible('suite') && el('explication').textContent.includes('Réponse interrompue') && window.envois===1","clic('suite')",""),
    ("visible('fiche') && window.envois===1 && el('revision').textContent==='Version 2'","clic('marque')",""),
    ("visible('sommaire') && tient()","el('liste').firstElementChild.click()",""),
    ("visible('fiche') && window.envois===1 && el('revision').textContent==='Version 2' && el('etat').textContent==='Avis enregistré'","window.dispatchEvent(new Event('pagehide'))",""),
    ("!visible('fiche') && !el('titre').textContent && visible('suite')","clic('suite')",""),
    ("visible('fiche') && el('revision').textContent==='Version 2'","clic('marque');clic('rechercher');el('filtre').value='phare';el('filtre').dispatchEvent(new Event('input'))",""),
    ("el('liste').children.length===1","el('liste').firstElementChild.click();el('choix').firstElementChild.click();el('choix').firstElementChild.click()",""),
    ("el('etat').textContent==='Pause à vérifier'","el('choix').firstElementChild.click();el('choix').firstElementChild.click()",""),
    ("el('etat').textContent==='Arrêt à vérifier' && tient()","clic('menu');clic('quitter')",""),
    ("visible('liaison') && el('accroche').textContent==='Session fermée' && !el('liste').children.length && !el('titre').textContent","","")
]
func etape(_ i: Int, _ essais: Int = 0) {
    if i == parcours.count { envoyer("Parcours terminé"); exit(0) }
    guard essais < 100 else { echec(i) }
    let (attente,action,nom) = parcours[i]
    let script = "(()=>{\n"+prelude+"\nif (!("+attente+")) return false;\n"+action+"\nreturn true})()"
    web.evaluateJavaScript(script) { valeur, erreur in
        let suivant = { DispatchQueue.main.asyncAfter(deadline: .now()+0.12) { etape(i+1) } }
        if erreur != nil || valeur as? Bool == false {
            DispatchQueue.main.asyncAfter(deadline: .now()+0.1) { etape(i,essais+1) }
        } else if nom == "accord" {
            guard let code = valeur as? String, code.range(of: #"^[0-9]{6}$"#, options: .regularExpression) != nil else { echec(i) }
            envoyer(code)
            suivant()
        } else if !nom.isEmpty {
            capture(nom,suivant)
        } else { suivant() }
    }
}
web.load(URLRequest(url: url))
DispatchQueue.main.asyncAfter(deadline: .now()+0.4) { etape(0) }
DispatchQueue.main.asyncAfter(deadline: .now()+30) { echec(92) }
app.run()
