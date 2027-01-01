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

/// Remembers what was last drawn to it.
private final class Kept: CAMetalLayer {
    private(set) var last: CAMetalDrawable?
    override func nextDrawable() -> CAMetalDrawable? {
        let next = super.nextDrawable()
        if let next { last = next }
        return next
    }
    /// Its pixels, as BGRA.
    func pixels() -> (bytes: [UInt8], width: Int, height: Int)? {
        guard let t = last?.texture, !t.isFramebufferOnly, let queue = t.device.makeCommandQueue(), let commands = queue.makeCommandBuffer(), let blit = commands.makeBlitCommandEncoder(),
              let to = t.device.makeBuffer(length: t.width * t.height * 4, options: .storageModeShared) else { return nil }
        blit.copy(from: t, sourceSlice: 0, sourceLevel: 0, sourceOrigin: MTLOrigin(), sourceSize: MTLSize(width: t.width, height: t.height, depth: 1), to: to, destinationOffset: 0, destinationBytesPerRow: t.width * 4, destinationBytesPerImage: to.length)
        blit.endEncoding()
        commands.commit()
        commands.waitUntilCompleted()
        return (Array(UnsafeRawBufferPointer(start: to.contents(), count: to.length)), t.width, t.height)
    }
}

@main enum Check {
    static func main() {
        setvbuf(stdout, nil, _IONBF, 0)
        var well = true
        func check(_ what: String, _ ok: Bool) { print(ok ? "ok    " : "FAILED", what); well = well && ok }
        func run(_ seconds: Double, until done: () -> Bool = { false }) { let end = Date() + seconds; while Date() < end, !autoreleasepool(invoking: done) { autoreleasepool { _ = RunLoop.main.run(until: Date() + 0.02) } } }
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
            let id = CommandLine.arguments[2]
            _ = choices(id, 4, 30, drawn: true)
            // the first rounds fill what the system keeps for the next time
            let rounds = (0..<4).map { _ in choices(id, 50, 0.1, drawn: false) }
            check("\(id): MB after each round of 50 fast choices: \(rounds)", rounds[3] < rounds[1] + 25 && Surfaces.shared.count == 0)
            exit(well ? 0 : 1)
        }

        let displays = [(CGSize(width: 1710, height: 1112), CGFloat(2)), (CGSize(width: 3840, height: 2160), 1)]
        // --rest scene [folder]: locked and unlocked again and again on two displays. At rest the scene goes, and a picture of it stays
        if CommandLine.arguments.count > 2, CommandLine.arguments[1] == "--rest" {
            let id = CommandLine.arguments[2], rounds = 8
            func wish(_ i: Int, _ mode: String) -> Wish {
                var wish = Wish(nil)
                (wish.size, wish.scale, wish.mode, wish.activity, wish.choice) = (displays[i].0, displays[i].1, mode, "active", id)
                return wish
            }
            ScenePicture.patience = 3.5 // it takes 2.5 s to come to rest
            var layers: [Kept] = []
            Surfaces.layer = { let l = Kept(); layers.append(l); return l }
            var ids = [UUID(), UUID()]
            func all(_ mode: String) { autoreleasepool { for (i, s) in ids.enumerated() { Surfaces.shared.update(s, wish(i, mode)) } } }
            func state() -> [(still: IOSurface?, live: Bool)] { ids.map(Surfaces.shared.state) }
            func asleep() -> Bool { state().allSatisfy { $0.still != nil && !$0.live } && Surfaces.shared.dozes(ids[0]) }
            autoreleasepool { for (i, s) in ids.enumerated() { _ = Surfaces.shared.acquire(s, wish(i, "locked")) } }
            run(60) { state().allSatisfy(\.live) }
            run(2)
            let moving = memory()
            all("default")
            run(3.3)
            // the last thing that was drawn, against what stays in its place
            let live = layers[1].pixels()
            run(20, until: asleep)
            layers = [] // they would keep what was drawn
            Surfaces.layer = { CAMetalLayer() }
            if let live, let s = state()[1].still {
                let a = s.baseAddress.assumingMemoryBound(to: UInt8.self), n = live.width * 4
                var sum = 0, most = 0, far = 0, count = 0
                for y in stride(from: 0, to: min(live.height, s.height), by: 3) { for x in stride(from: 0, to: min(n, s.width * 4), by: 1) where x % 4 != 3 {
                    let d = abs(Int(live.bytes[y * n + x]) - Int(a[y * s.bytesPerRow + x]))
                    (sum, most, far, count) = (sum + d, max(most, d), far + (d > 8 ? 1 : 0), count + 1)
                } }
                check("\(id): the picture that stays is the last one drawn: off by \(String(format: "%.3f", Double(sum) / Double(count))) of 255 on average, \(String(format: "%.2f", 100 * Double(far) / Double(count)))% by more than 8", s.width == live.width && s.height == live.height && Double(sum) / Double(count) < 2)
            } else { check("\(id): the picture that stays can be compared", false) }
            check("\(id): both displays share it", state()[0].still === state()[1].still && asleep())
            run(3.5)
            let first = memory()
            print("       \(id): \(moving) MB in motion, \(first) MB at rest without the scene")

            // what the agent asks for meanwhile does not bring the scene back
            var got: IOSurface?, done = false
            let (began, drew) = (CACurrentMediaTime(), ids.map(Surfaces.shared.frames))
            Surfaces.shared.snapshot(ids[0]) { s in DispatchQueue.main.async { got = s; done = true } }
            run(5) { done }
            let took = CACurrentMediaTime() - began
            autoreleasepool {
                if let got, let image = image(of: got), CommandLine.arguments.count > 3 {
                    try? NSBitmapImageRep(cgImage: image).representation(using: .png, properties: [:])?.write(to: URL(fileURLWithPath: CommandLine.arguments[3]).appendingPathComponent("\(id)-rest.png"))
                }
            }
            check("\(id): a still of \(got?.width ?? 0)x\(got?.height ?? 0) from it after \(Int(took * 1000)) ms", got?.width == 3420 && got?.height == 2224)
            got = nil // so that it does not count below
            autoreleasepool { Surfaces.shared.invalidate(ids[1]); ids[1] = UUID(); _ = Surfaces.shared.acquire(ids[1], wish(1, "default")) }
            run(1)
            check("\(id): a display that is plugged in gets it, too, and no frame was drawn", asleep() && Surfaces.shared.frames(ids[0]) == drew[0] && Surfaces.shared.frames(ids[1]) == 0)

            // again and again; once it is unlocked before the scene is back
            var back: [Int] = [], after: [Int] = [], good = true
            for i in 0..<rounds { autoreleasepool {
                let drew = Surfaces.shared.frames(ids[0]), began = CACurrentMediaTime()
                all("locked")
                if i == 2 { run(0.3); all("default"); run(0.2); all("locked") }
                good = good && state().allSatisfy { $0.still != nil } // no gap
                run(30) { state().allSatisfy(\.live) }
                back.append(Int((CACurrentMediaTime() - began) * 1000))
                run(1.5)
                good = good && Surfaces.shared.frames(ids[0]) > drew + 20 && state().allSatisfy { $0.still == nil }
                all("default")
                run(30, until: asleep)
                good = good && asleep()
                run(3.5) // what was freed goes back to the system a little later
                after.append(memory())
                print("       \(id): round \(i + 1), \(after[i]) MB")
            } }
            check("\(id): comes back each time", good)
            print("       \(id): ms until it moved again: \(back)")
            print("       \(id): MB at rest after each round: \(after)")
            check("\(id): locked \(rounds) times, \(after.last! - after[1]) MB more at rest from the second to the last", after.last! - after[1] < 30)
            exit(well ? 0 : 1)
        }

        // --displays scene: what it takes as the wallpaper of two displays, a MacBook's own and one in 4K
        if CommandLine.arguments.count > 2, CommandLine.arguments[1] == "--displays" {
            ScenePicture.patience = 1e6 // this is about the scene itself
            let id = CommandLine.arguments[2], places = displays.map { (size, scale) -> (UUID, Wish) in
                var wish = Wish(nil)
                (wish.size, wish.scale, wish.mode, wish.activity, wish.choice) = (size, scale, "locked", "active", id)
                return (UUID(), wish)
            }
            var layers: [Kept] = []
            Surfaces.layer = { let l = Kept(); layers.append(l); return l }
            autoreleasepool { for (place, wish) in places { _ = Surfaces.shared.acquire(place, wish) } }
            func frames() -> [UInt64] { places.map { Surfaces.shared.frames($0.0) } }
            run(60) { frames().allSatisfy { $0 > 30 } }
            let begun = frames()
            var most = 0
            for _ in 0..<12 { run(0.5); most = max(most, memory()) }
            let moved = zip(frames(), begun).map { $0 - $1 }
            autoreleasepool { for (place, var wish) in places { wish.mode = "default"; Surfaces.shared.update(place, wish) } }
            run(5)
            let rest = frames()
            run(3)
            print("       \(id) on two displays: \(moved) frames in 6 s, \(most) MB in motion, \(memory()) MB at rest")
            check("\(id): draws on both displays, and nothing at rest", moved.allSatisfy { $0 > 60 } && frames() == rest)

            // both show the same picture, and the smaller one the middle of it, in its own shape
            let (small, large) = (layers[0].pixels(), layers[1].pixels())
            if let small, let large, small.width <= large.width, small.height <= large.height {
                let (x, y) = ((large.width - small.width) / 2, (large.height - small.height) / 2)
                let same = (0..<small.height).allSatisfy { i in
                    let (a, b) = (i * small.width * 4, ((i + y) * large.width + x) * 4)
                    return small.bytes[a..<a + small.width * 4] == large.bytes[b..<b + small.width * 4]
                }
                let colors = Set(stride(from: 0, to: small.bytes.count, by: 4004).map { small.bytes[$0..<$0 + 3].map { $0 } }).count
                check("\(id): \(small.width)x\(small.height) is the middle of \(large.width)x\(large.height), with \(colors) colors", same && colors > 20 && abs(Double(small.width) / Double(small.height) - 1710 / 1112) < 0.002)
            } else { check("\(id): both layers can be read", false) }

            // a still for the smaller one has its shape, too
            var got: IOSurface?, done = false
            Surfaces.shared.snapshot(places[0].0) { s in DispatchQueue.main.async { got = s; done = true } }
            run(5) { done }
            if let got, let image = image(of: got), CommandLine.arguments.count > 3 {
                try? NSBitmapImageRep(cgImage: image).representation(using: .png, properties: [:])?.write(to: URL(fileURLWithPath: CommandLine.arguments[3]).appendingPathComponent("\(id)-display.png"))
            }
            check("\(id): a still of \(got?.width ?? 0)x\(got?.height ?? 0)", got?.width == 3420 && got?.height == 2224)

            // the large display is unplugged: the other one gets the scene to itself, and still moves when locked
            autoreleasepool { Surfaces.shared.invalidate(places[1].0) }
            run(7)
            let before = Surfaces.shared.frames(places[0].0)
            autoreleasepool { var wish = places[0].1; wish.mode = "locked"; Surfaces.shared.update(places[0].0, wish) }
            run(3)
            let alone = layers[0].last?.texture
            check("\(id): the layers are to be seen", layers[0].opacity == 1 && layers[1].opacity == 1)
            check("\(id): goes on with one display, \(Surfaces.shared.frames(places[0].0) - before) frames in 3 s at \(alone?.width ?? 0)x\(alone?.height ?? 0), \(memory()) MB", Surfaces.shared.frames(places[0].0) - before > 45 && Surfaces.shared.count == 1)

            // plugged in and out again and again, for a while with it at rest and for a while moving
            func plug(_ n: Int) -> Int {
                for i in 0..<n {
                    let id = UUID()
                    autoreleasepool { var wish = places[1].1; wish.mode = i % 2 == 0 ? "locked" : "default"; _ = Surfaces.shared.acquire(id, wish) }
                    run(0.7)
                    autoreleasepool { Surfaces.shared.invalidate(id) }
                    run(0.5)
                }
                run(8)
                return memory()
            }
            layers = [] // they would keep what was drawn
            Surfaces.layer = { CAMetalLayer() }
            let all = [plug(4), plug(8), plug(8)]
            print("       \(id): plugged in and out, MB after each round: \(all)")
            check("\(id): plugged in and out 16 more times, \(all.last! - all[0]) MB more", all.last! - all[0] < 100 && Surfaces.shared.count == 1)
            exit(well ? 0 : 1)
        }

        // all at once, to be done sooner; each on a layer that no window has
        let all = Choice.all.map { choice -> (choice: Choice, picture: Picture, remote: CAContext) in
            let root = CALayer(), layer = CAMetalLayer(), remote = CAContext.remoteContext(options: [:])!
            let picture: Picture = choice.library == nil ? Pattern() : ScenePicture(choice, screen: 60, alone: true)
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
