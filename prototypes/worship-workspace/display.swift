import AppKit

final class Audience: NSObject, NSApplicationDelegate {
    private struct Output {
        let window: NSWindow
        let owner: String
        let role: String
        var revision: Int?
    }

    private var outputs: [UInt32: Output] = [:]
    private var identifiers: [UInt32: NSWindow] = [:]

    private func id(_ screen: NSScreen) -> UInt32 {
        (screen.deviceDescription[NSDeviceDescriptionKey("NSScreenNumber")] as? NSNumber)?.uint32Value ?? 0
    }

    func applicationDidFinishLaunching(_ notification: Notification) {
        NotificationCenter.default.addObserver(
            self, selector: #selector(screensChanged),
            name: NSApplication.didChangeScreenParametersNotification, object: nil
        )
        report()
        DispatchQueue.global(qos: .userInitiated).async {
            while let line = readLine() {
                guard let data = line.data(using: .utf8),
                      let command = (try? JSONSerialization.jsonObject(with: data)) as? [String: Any]
                else { continue }
                DispatchQueue.main.async { self.receive(command) }
            }
            DispatchQueue.main.async { NSApp.terminate(nil) }
        }
    }

    @objc private func screensChanged() {
        for window in identifiers.values { window.orderOut(nil) }
        identifiers.removeAll()
        for (target, output) in outputs {
            if let screen = NSScreen.screens.first(where: { id($0) == target }) {
                output.window.setFrame(screen.frame, display: true)
            } else {
                closeOutput(target)
            }
        }
        report()
    }

    private func closeOutput(_ target: UInt32) {
        outputs.removeValue(forKey: target)?.window.orderOut(nil)
    }

    private func identify(_ screen: NSScreen) {
        let target = id(screen)
        identifiers[target]?.orderOut(nil)
        let number = (NSScreen.screens.firstIndex { id($0) == target } ?? 0) + 1
        let area = screen.visibleFrame
        let width = min(area.width * 0.8, 620)
        let rect = NSRect(x: area.midX - width / 2, y: area.midY - 92, width: width, height: 184)
        let badge = NSWindow(contentRect: rect, styleMask: .borderless, backing: .buffered, defer: false)
        badge.setFrame(rect, display: false)
        badge.level = NSWindow.Level(rawValue: NSWindow.Level.screenSaver.rawValue + 1)
        badge.backgroundColor = NSColor(srgbRed: 0.1, green: 0.26, blue: 0.2, alpha: 0.96)
        badge.collectionBehavior = [.canJoinAllSpaces, .stationary, .ignoresCycle]
        badge.ignoresMouseEvents = true
        let label = NSTextField(labelWithString: "\(number)  ·  \(screen.localizedName)")
        label.frame = NSRect(x: 16, y: 58, width: width - 32, height: 68)
        label.font = .systemFont(ofSize: 44, weight: .semibold)
        label.alignment = .center
        label.textColor = .white
        badge.contentView?.addSubview(label)
        identifiers[target] = badge
        badge.orderFrontRegardless()
        DispatchQueue.main.asyncAfter(deadline: .now() + 5) { [weak self, weak badge] in
            guard let self, let badge, self.identifiers[target] === badge else { return }
            badge.orderOut(nil)
            self.identifiers.removeValue(forKey: target)
        }
    }

    private func report(request: Int? = nil, error: String? = nil) {
        var state: [String: Any] = [
            "screens": NSScreen.screens.enumerated().map { index, screen in
                ["id": id(screen), "name": screen.localizedName, "number": index + 1,
                 "builtIn": CGDisplayIsBuiltin(id(screen)) != 0] as [String: Any]
            },
            "outputs": outputs.map { target, output in
                ["id": target, "role": output.role, "owner": output.owner,
                 "revision": output.revision as Any? ?? NSNull()] as [String: Any]
            },
        ]
        if let request { state["request"] = request }
        if let error { state["error"] = error }
        guard let data = try? JSONSerialization.data(withJSONObject: state) else { return }
        FileHandle.standardOutput.write(data + Data([10]))
    }

    private func receive(_ command: [String: Any]) {
        let request = command["request"] as? Int
        guard let session = command["session"] as? String else { return }
        let target = command["display"] as? UInt32
        if command["action"] as? String == "close" {
            for (id, output) in outputs where output.owner == session && (target == nil || target == id) {
                closeOutput(id)
            }
            report(request: request)
            return
        }
        if command["action"] as? String == "identify" {
            let screens = NSScreen.screens.filter { screen in target == nil || id(screen) == target }
            for screen in screens { identify(screen) }
            report(request: request, error: screens.isEmpty ? "Nie znaleziono ekranu." : nil)
            return
        }
        guard let target else {
            report(request: request, error: "Nie wybrano ekranu.")
            return
        }
        let source = command["source"] as? UInt32
        if command["action"] as? String == "open" {
            guard let role = command["role"] as? String, ["live", "preview"].contains(role),
                  let screen = NSScreen.screens.first(where: { id($0) == target }) else {
                report(request: request, error: "Ekran jest odłączony.")
                return
            }
            guard outputs[target]?.owner == nil || outputs[target]?.owner == session else {
                report(request: request, error: "Ekran jest używany w innym oknie operatora.")
                return
            }
            if let source, (outputs[source]?.owner != session || outputs[source]?.role != role) {
                report(request: request, error: "Źródłowy ekran nie wyświetla już tego obrazu.")
                return
            }
            closeOutput(target)
            let output = NSWindow(contentRect: screen.frame, styleMask: .borderless, backing: .buffered, defer: false)
            output.setFrame(screen.frame, display: false)
            output.backgroundColor = .black
            output.level = .screenSaver
            output.collectionBehavior = [.canJoinAllSpaces, .stationary, .ignoresCycle]
            output.ignoresMouseEvents = true
            outputs[target] = Output(window: output, owner: session, role: role)
        }
        guard let output = outputs[target], output.owner == session,
              output.role == command["role"] as? String else {
            report(request: request, error: "Brak aktywnego wyjścia.")
            return
        }
        let window = output.window
        let frame = command["frame"] as? [String: String]
        let content = NSView(frame: window.contentRect(forFrameRect: window.frame))
        let text = NSTextField(wrappingLabelWithString: [frame?["text"], frame?["reference"]].compactMap { $0 }.filter { !$0.isEmpty }.joined(separator: "\n"))
        text.font = .systemFont(ofSize: max(24, min(window.frame.width * 0.045, window.frame.height * 0.09)), weight: .semibold)
        text.textColor = .white
        text.alignment = .center
        text.translatesAutoresizingMaskIntoConstraints = false
        content.addSubview(text)
        NSLayoutConstraint.activate([
            text.centerXAnchor.constraint(equalTo: content.centerXAnchor),
            text.centerYAnchor.constraint(equalTo: content.centerYAnchor),
            text.widthAnchor.constraint(equalTo: content.widthAnchor, multiplier: 0.86),
            text.heightAnchor.constraint(lessThanOrEqualTo: content.heightAnchor, multiplier: 0.86),
        ])
        window.contentView = content
        window.orderFrontRegardless()
        window.displayIfNeeded()
        outputs[target]?.revision = command["revision"] as? Int
        if let source, source != target { closeOutput(source) }
        report(request: request)
    }
}

let app = NSApplication.shared
let audience = Audience()
app.setActivationPolicy(.accessory)
app.delegate = audience
app.run()
