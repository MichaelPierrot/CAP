import WebKit
import AppKit
import Foundation

let app=NSApplication.shared
app.setActivationPolicy(.prohibited)
final class Check: NSObject,WKScriptMessageHandler {
    func userContentController(_ u:WKUserContentController,didReceive message:WKScriptMessage){
        guard let report=message.body as? String else {exit(2)}
        print("WebKit",report)
        exit(report.contains(", 0 échecs") ? 0 : 1)
    }
}
let config=WKWebViewConfiguration()
config.websiteDataStore = .nonPersistent()
config.preferences.inactiveSchedulingPolicy = .none
config.userContentController.add(Check(), name:"verification")
let web=WKWebView(frame:CGRect(x:0,y:0,width:1500,height:950),configuration:config)
// WebKit diffère le chargement des médias sur une vue sans fenêtre.
// La fenêtre n’est jamais présentée et le signal de test reste silencieux.
let fenetre=NSWindow(contentRect:web.frame,styleMask:.borderless,backing:.buffered,defer:false)
fenetre.contentView=web
let page=try String(contentsOfFile:CommandLine.arguments[1],encoding:.utf8)
let attr=String(data:try JSONEncoder().encode(page),encoding:.utf8)!.replacingOccurrences(of:"<",with:"\\u003c")
let suite=try String(contentsOfFile:"tests/navigation.html",encoding:.utf8)
    .replacingOccurrences(of:"/*DOCUMENT*/''",with:attr)
web.loadHTMLString(suite,baseURL:nil)
DispatchQueue.main.asyncAfter(deadline:.now()+90){print("Délai de test écoulé");exit(2)}
app.run()
