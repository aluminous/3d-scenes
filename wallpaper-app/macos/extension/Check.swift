#if CHECK
import AppKit

/// Without the agent: whether what the extension answers arrives on the other end of a connection in the system's own protocol, and whether the scenes draw to a layer without a window.
@objc private protocol Giver { func give(_ what: String, _ reply: @escaping (NSObject?) -> Void) }
private final class Door: NSObject, NSXPCListenerDelegate, Giver {
    static let interface: NSXPCInterface = {
        let i = NSXPCInterface(with: Giver.self), names = ["WallpaperRemoteContextXPC", "WallpaperSnapshotXPC", "WallpaperSettingsViewModelsXPC"]
        i.setClasses(NSSet(array: names.compactMap { objc_getClass($0) }) as! Set<AnyHashable>, for: #selector(Giver.give(_:_:)), argumentIndex: 0, ofReply: true)
        return i
    }()
    func listener(_: NSXPCListener, shouldAcceptNewConnection c: NSXPCConnection) -> Bool {
        (c.exportedInterface, c.exportedObject) = (Self.interface, self)
        c.resume()
        return true
    }
    func give(_ what: String, _ reply: @escaping (NSObject?) -> Void) {
        reply(what == "context" ? Private.context(4711) : what == "tiles" ? Choice.tiles() : still(width: 64, height: 32) { _, _ in true }.flatMap(Private.snapshot))
    }
}

@main enum Check {
    static func main() {
        setvbuf(stdout, nil, _IONBF, 0)
        var well = true
        func check(_ what: String, _ ok: Bool) { print(ok ? "ok    " : "FAILED", what); well = well && ok }
        func run(_ seconds: Double, until done: () -> Bool = { false }) { let end = Date() + seconds; while Date() < end, !done() { RunLoop.main.run(until: Date() + 0.02) } }
        check("the framework has all that is needed", Private.load())

        // through a connection and back, as the system's classes write and read themselves
        let listener = NSXPCListener.anonymous(), door = Door(), c: NSXPCConnection
        listener.delegate = door
        listener.resume()
        c = NSXPCConnection(listenerEndpoint: listener.endpoint)
        c.remoteObjectInterface = Door.interface
        c.resume()
        let far = c.remoteObjectProxyWithErrorHandler { check("connection: \($0)", false) } as! Giver
        func inside(_ what: String) -> String {
            var got: NSObject?, done = false
            far.give(what) { a in DispatchQueue.main.async { got = a; done = true } }
            run(5) { done }
            return got.map { a in Mirror(reflecting: a).children.map { String(describing: $0.value) }.joined() } ?? "nothing"
        }
        let context = inside("context"), snapshot = inside("snapshot"), tiles = inside("tiles")
        check("a context arrives: \(context)", context.contains("4711"))
        check("a snapshot arrives: \(snapshot.prefix(120))", snapshot.contains("IOSurface") || snapshot.contains("64"))
        check("the tiles arrive: \(Choice.all.map(\.id))", Choice.all.allSatisfy { tiles.contains($0.id) })

        // --choices scene: the memory has to come back after choosing it again and again, both slowly, so that it draws each time, and fast, as somebody who clicks through the tiles
        func memory() -> Int {
            var info = task_vm_info_data_t(), count = mach_msg_type_number_t(MemoryLayout<task_vm_info_data_t>.size / MemoryLayout<natural_t>.size)
            let ok = withUnsafeMutablePointer(to: &info) { $0.withMemoryRebound(to: integer_t.self, capacity: Int(count)) { task_info(mach_task_self_, task_flavor_t(TASK_VM_INFO), $0, &count) } }
            return ok == KERN_SUCCESS ? Int(info.phys_footprint) >> 20 : -1
        }
        func choices(_ id: String, _ n: Int, _ seconds: Double, drawn: Bool) -> Int {
            var most = 0, drew = 0, last: UUID?
            for _ in 0..<n {
                let next = UUID()
                var wish = Wish(nil)
                (wish.size, wish.scale, wish.mode, wish.activity, wish.choice) = (CGSize(width: 1280, height: 800), 2, "idle", "active", id)
                autoreleasepool { // the agent's calls come through the run loop, which has one
                    _ = Surfaces.shared.acquire(next, wish)
                    if let last { Surfaces.shared.invalidate(last) }
                }
                last = next
                run(seconds) { drawn && Surfaces.shared.frames(next) > 0 }
                drew += Surfaces.shared.frames(next) > 0 ? 1 : 0
                most = max(most, memory())
            }
            if let last { Surfaces.shared.invalidate(last) }
            // what is still loading goes when it is done
            var least = Int.max, since = Date()
            run(40) { let m = memory(); if m < least - 2 { (least, since) = (m, Date()) }; return Surfaces.shared.count == 0 && -since.timeIntervalSinceNow > 6 }
            print("       \(id), \(n) choices \(drawn ? "slowly" : "fast"): \(drew) drew, at most \(most) MB, \(memory()) MB after")
            return memory()
        }
        if CommandLine.arguments.count > 2, CommandLine.arguments[1] == "--choices" {
            let id = CommandLine.arguments[2], once = choices(id, 2, 30, drawn: true), slow = choices(id, 8, 30, drawn: true), fast = choices(id, 50, 0.15, drawn: false)
            check("\(id): \(once) MB after 2 choices, \(slow) after 8 more, \(fast) after 50 fast ones", slow < once + 40 && fast < once + 40 && Surfaces.shared.count == 0)
            exit(well ? 0 : 1)
        }

        // all at once, to be done sooner; each on a layer that no window has
        let all = Choice.all.map { choice -> (choice: Choice, picture: Picture, remote: CAContext) in
            let root = CALayer(), layer = CAMetalLayer(), remote = CAContext.remoteContext(options: [:])!
            let picture: Picture = choice.library == nil ? Pattern() : ScenePicture(choice, screen: 60)
            root.frame = CGRect(x: 0, y: 0, width: 640, height: 400)
            layer.frame = root.bounds
            root.addSublayer(layer)
            remote.layer = root
            picture.show(in: layer, width: 1280, height: 800, scale: 2)
            picture.present(moving: true)
            return (choice, picture, remote)
        }
        let frames = { all.map(\.picture.frames) }
        // the first time Metal has to compile all shaders, which takes a while on a busy Mac
        let start = Date()
        run(90) { frames().allSatisfy { $0 > 5 } }
        print("       all drew after \(Int(Date().timeIntervalSince(start))) s")
        let begun = frames()
        run(3)
        let moved = frames()
        all.forEach { $0.picture.present(moving: false) }
        run(4)
        let rest = frames()
        run(1)
        let later = frames()
        for (i, (choice, picture, _)) in all.enumerated() {
            check("\(choice.id): \(moved[i] - begun[i]) frames in 3 s without a window \(picture.problem)", moved[i] - begun[i] > 30)
            check("\(choice.id): none at rest, \(rest[i] - moved[i]) until then", later[i] == rest[i])
            let s = still(width: 1280, height: 800) { picture.write(width: 1280, height: 800, to: $0, row: $1, patience: 2) }
            check("\(choice.id): gives a picture at rest", s != nil)
            if let image = s.flatMap(image(of:)), CommandLine.arguments.count > 1 {
                try? NSBitmapImageRep(cgImage: image).representation(using: .png, properties: [:])?.write(to: URL(fileURLWithPath: CommandLine.arguments[1]).appendingPathComponent("\(choice.id).png"))
            }
            picture.hide()
        }

        exit(well ? 0 : 1)
    }
}
#endif
