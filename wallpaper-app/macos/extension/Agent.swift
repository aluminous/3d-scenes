import AppKit
import ExtensionFoundation
import Security

/// What WallpaperAgent asks of the extension. The names are those of the system's WallpaperExtensionXPCProtocol, which `Private.load` compares them with.
final class Agent: NSObject {
    typealias Done = (NSError?) -> Void
    typealias Answer = (NSObject?, NSError?) -> Void
    private static let failed = NSError(domain: "us.alumino.everpane.trial", code: 1)
    private static func main(_ f: @escaping () -> Void) { DispatchQueue.main.async(execute: f) }

    @objc(acquireWithId:request:reply:) func acquire(_ id: NSObject, _ request: NSObject, _ reply: @escaping Answer) {
        log("request: \(String(describing: Mirror(reflecting: request).children.first?.value ?? request).prefix(1500))")
        let (surface, wish) = (Read.uuid(id), Wish(request))
        Self.main {
            let context = surface.flatMap { Surfaces.shared.acquire($0, wish) }.flatMap(Private.context)
            reply(context, context == nil ? Self.failed : nil)
        }
    }
    @objc(updateWithId:request:reply:) func update(_ id: NSObject, _ request: NSObject, _ reply: @escaping Done) {
        let (surface, wish) = (Read.uuid(id), Wish(request))
        Self.main { if let surface { Surfaces.shared.update(surface, wish) }; reply(nil) }
    }
    @objc(invalidateWithId:reply:) func invalidate(_ id: NSObject, _ reply: @escaping Done) {
        let surface = Read.uuid(id)
        Self.main { if let surface { Surfaces.shared.invalidate(surface) }; reply(nil) }
    }
    @objc(snapshotWithId:reply:) func snapshot(_ id: NSObject, _ reply: @escaping Answer) {
        let surface = Read.uuid(id)
        Self.main { Surfaces.shared.snapshot(surface) { let s = $0.flatMap(Private.snapshot); reply(s, s == nil ? Self.failed : nil) } }
    }
    @objc(provideSettingsViewModelsWithContentTypes:reply:) func settings(_ types: NSObject, _ reply: @escaping Answer) {
        let tiles = Choice.tiles()
        log("tiles: \(tiles == nil ? "NONE" : Choice.all.map(\.id).joined(separator: ", "))")
        reply(tiles, tiles == nil ? Self.failed : nil)
    }

    // the rest has nothing to do here
    @objc(selectedChoicesDidChangeFor:reply:) func selected(_ ids: NSObject, _ reply: Done) { log("selected"); reply(nil) }
    @objc(restoreSelectedChoicesFor:reply:) func restore(_ ids: NSObject, _ reply: Done) { log("restore"); reply(nil) }
    @objc(handleNotificationWithNamed:reply:) func notification(_ name: NSString, _ reply: Done) { log("notification \(name)"); reply(nil) }
    @objc(migrateSelectedChoiceFor:reply:) func migrate(_ choice: NSObject, _ reply: Answer) { reply(choice, nil) }
    @objc(migrateFrom:to:reply:) func migrate(_ from: NSObject, _ to: NSObject, _ reply: Done) { reply(nil) }
    @objc(addChoiceRequestWithChoiceRequest:onBehalfOfProcess:reply:) func add(_ request: NSObject, _ process: NSObject, _ reply: Answer) { reply(nil, Self.failed) }
    @objc(removeChoiceRequestWithChoiceRequest:reply:) func remove(_ request: NSObject, _ reply: Done) { reply(nil) }
    @objc(invokeContextMenuActionWithMenuItemID:groupItemID:reply:) func menu(_ item: NSString, _ group: NSString, _ reply: Done) { reply(nil) }
    @objc(skipShuffledContentWithId:reply:) func skip(_ id: NSObject, _ reply: Done) { reply(nil) }
    @objc(canSkipShuffledContentWithId:reply:) func canSkip(_ id: NSObject, _ reply: (Bool, NSError?) -> Void) { reply(false, nil) }
    @objc(handleDebugRequestFor:reply:) func debug(_ request: NSObject, _ reply: Answer) { reply(nil, Self.failed) }
    @objc(isChoiceDownloadedWith:reply:) func isHere(_ choice: NSObject, _ reply: (NSNumber?, NSError?) -> Void) { reply(true, nil) }
    @objc(downloadWithChoiceID:reply:) func download(_ choice: NSObject, _ reply: Done) -> Progress { reply(nil); return Progress(totalUnitCount: 0) }
    @objc(pauseDownloadFor:reply:) func pause(_ choice: NSObject, _ reply: Done) { reply(nil) }
    @objc(cancelDownloadFor:reply:) func cancel(_ choice: NSObject, _ reply: Done) { reply(nil) }
    @objc(resumeDownloadFor:reply:) func resume(_ choice: NSObject, _ reply: Done) { reply(nil) }
    @objc(removeDownloadFor:reply:) func drop(_ choice: NSObject, _ reply: Done) { reply(nil) }

    /// Answers on this connection, in the system's own protocol. That says which classes each call may bring.
    static func take(_ connection: NSXPCConnection) {
        class_addProtocol(Agent.self, Private.called!)
        connection.exportedInterface = NSXPCInterface(with: Private.called!)
        connection.exportedObject = Agent()
        connection.remoteObjectInterface = NSXPCInterface(with: Private.calls!)
        connection.resume()
    }
    /// Only the system itself may ask.
    static func isApple(_ pid: pid_t) -> Bool {
        var code: SecCode?, rule: SecRequirement?
        guard pid > 0, SecCodeCopyGuestWithAttributes(nil, [kSecGuestAttributePid: pid] as CFDictionary, [], &code) == errSecSuccess, let code,
              SecRequirementCreateWithString("anchor apple" as CFString, [], &rule) == errSecSuccess else { return false }
        return SecCodeCheckValidity(code, [], rule) == errSecSuccess
    }
}

#if !CHECK
/// build.sh makes `_NSExtensionMain` the first thing to run, which then makes one of these.
@main final class Wallpaper: AppExtension {
    private let fits: Bool
    required init() {
        log("start, process \(getpid()), \(ProcessInfo.processInfo.operatingSystemVersionString)")
        keepMetalFromLocking()
        fits = Private.load()
    }
    var configuration: some AppExtensionConfiguration {
        ConnectionHandler { [fits] connection in
            let apple = Agent.isApple(connection.processIdentifier)
            log("connection from process \(connection.processIdentifier): \(fits && apple ? "taken" : "refused, fits \(fits), apple \(apple)")")
            if fits && apple { Agent.take(connection) }
            return fits && apple
        }
    }
}
#endif
