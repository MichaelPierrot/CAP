import AppKit
import WebKit

// The two resources are the public, self-contained demos. No native data bridge.
@MainActor
final class Demo: NSObject, NSApplicationDelegate, WKNavigationDelegate {
    private var window: NSWindow?
    private let links = Set([
        "issues/new?template=retour.yml", "issues/new?template=feedback.yml",
        "blob/main/LICENSE.md", "blob/main/LICENSE.en.md", "tree/main"
    ].map { "https://github.com/MichaelPierrot/CAP/" + $0 })

    func applicationDidFinishLaunching(_ notification: Notification) {
        let menu = NSMenu()
        let appMenu = NSMenu()
        menu.addItem(withTitle: "CAP", action: nil, keyEquivalent: "").submenu = appMenu
        appMenu.addItem(withTitle: "Quitter CAP / Quit CAP", action: #selector(NSApplication.terminate(_:)), keyEquivalent: "q")
        let edit = NSMenu(title: "Édition / Edit")
        menu.addItem(withTitle: edit.title, action: nil, keyEquivalent: "").submenu = edit
        for (name, action, key) in [
            ("Couper / Cut", "cut:", "x"), ("Copier / Copy", "copy:", "c"),
            ("Coller / Paste", "paste:", "v"), ("Tout sélectionner / Select All", "selectAll:", "a")
        ] {
            edit.addItem(withTitle: name, action: NSSelectorFromString(action), keyEquivalent: key)
        }
        NSApp.mainMenu = menu

        let languages = Locale.preferredLanguages.compactMap { Locale(identifier: $0).language.languageCode?.identifier }
        let preferred = languages.first { $0 == "fr" || $0 == "en" }
        let example = preferred == "fr" ? "Essayer-CAP" : "Try-CAP"
        guard let file = Bundle.main.url(forResource: example, withExtension: "html"),
              let html = try? String(contentsOf: file, encoding: .utf8) else {
            let alert = NSAlert()
            alert.messageText = "CAP · Exemple indisponible / Example unavailable"
            alert.runModal()
            NSApp.terminate(nil)
            return
        }
        let config = WKWebViewConfiguration()
        config.websiteDataStore = .nonPersistent()
        let view = WKWebView(frame: .zero, configuration: config)
        view.navigationDelegate = self
        let w = NSWindow(contentRect: NSRect(x: 0, y: 0, width: 1080, height: 740),
                         styleMask: [.titled, .closable, .resizable, .miniaturizable],
                         backing: .buffered, defer: false)
        w.title = "CAP · Démo / Demo"
        w.contentMinSize = NSSize(width: 350, height: 420)
        w.isReleasedWhenClosed = false
        w.contentView = view
        if let screen = w.screen {
            w.setFrame(NSRect(origin: screen.visibleFrame.origin,
                       size: NSSize(width: min(w.frame.width, screen.visibleFrame.width),
                                    height: min(w.frame.height, screen.visibleFrame.height))),
                       display: false)
        }
        w.center()
        window = w
        w.makeKeyAndOrderFront(nil)
        w.makeFirstResponder(view)
        NSApp.activate()
        view.loadHTMLString(html, baseURL: nil)
    }

    func webViewWebContentProcessDidTerminate(_ webView: WKWebView) {
        let alert = NSAlert()
        alert.messageText = "CAP · Affichage interrompu / Display interrupted"
        alert.informativeText = "Relancez la démo ou essayez la version web. / Restart the demo or try the web version."
        alert.runModal()
        NSApp.terminate(nil)
    }

    func webView(_ webView: WKWebView, decidePolicyFor action: WKNavigationAction,
                 decisionHandler: @escaping (WKNavigationActionPolicy) -> Void) {
        let url = action.request.url
        if action.targetFrame?.isMainFrame == true && url?.absoluteString == "about:blank" {
            decisionHandler(.allow)
            return
        }
        decisionHandler(.cancel)
        if action.navigationType == .linkActivated, let url, links.contains(url.absoluteString) {
            NSWorkspace.shared.open(url)
        }
    }

    func applicationShouldTerminateAfterLastWindowClosed(_ sender: NSApplication) -> Bool { true }
}

@main
enum Launch {
    @MainActor
    static func main() {
        let app = NSApplication.shared
        let demo = Demo()
        app.setActivationPolicy(.regular)
        app.delegate = demo
        withExtendedLifetime(demo) { app.run() }
    }
}
