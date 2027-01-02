import AppKit
import IOSurface

/// What the agent says of a surface. An update may leave parts out.
struct Wish: CustomStringConvertible {
    var display: CGDirectDisplayID?, size: CGSize?, scale: CGFloat?, mode: String?, activity: String?, preview: Bool?, choice: String?
    init(_ request: Any?) {
        guard let request else { return }
        display = Read.field("directDisplayID", in: request) as? UInt32
        size = Read.field("size", in: request) as? CGSize
        scale = Read.field("scaleFactor", in: request) as? CGFloat
        mode = Read.field("presentationMode", in: request).map(Read.name)
        activity = Read.field("activityState", in: request).map(Read.name)
        preview = Read.field("isPreview", in: request) as? Bool
        choice = (Read.field("configuration", in: request) as? Data).flatMap { String(data: $0, encoding: .utf8) }
    }
    mutating func take(_ new: Wish) {
        display = new.display ?? display
        size = new.size ?? size
        scale = new.scale ?? scale
        mode = new.mode ?? mode
        activity = new.activity ?? activity
        preview = new.preview ?? preview
        choice = new.choice ?? choice
    }
    var description: String { "display \(display.map(String.init) ?? "?"), \(size.map { "\(Int($0.width))x\(Int($0.height))" } ?? "?") @\(scale ?? 0), \(mode ?? "?"), \(activity ?? "?")\(preview == true ? ", preview" : ""), \(choice ?? "?")" }
}

/// Each place where the system shows the wallpaper: a display's desktop and lock screen, or the preview in System Settings. Each has a layer, a picture and a state
/// of its own, or a preview at rest would stop the desktop. Main thread only.
final class Surfaces {
    static let shared = Surfaces()
    /// A choice in System Settings drops a surface and asks for it again shortly after.
    private static let grace = 5.0
    /// Only for the check, which looks at what arrives in them.
    static var layer: () -> CAMetalLayer = { CAMetalLayer() }
    /// The preview is as small as a tile, but the agent asks for it in the size of the display.
    private static let preview = 960.0

    final class Surface: Stand {
        let id: UUID, context: CAContext, root = CALayer()
        var wish: Wish, choice: Choice, end: DispatchWorkItem?
        var picture: ScenePicture! { didSet { (metal, still) = (nil, nil) } }
        /// What the picture draws to, above the `still` that is shown while it does not.
        var metal: CAMetalLayer?, still: IOSurface?
        init(id: UUID, context: CAContext, wish: Wish, choice: Choice) { (self.id, self.context, self.wish, self.choice) = (id, context, wish, choice) }
        var points: CGSize { wish.size ?? CGSize(width: 1440, height: 900) }
        var scale: CGFloat { wish.scale ?? 2 }
        var pixels: (Int, Int) { (max(Int((points.width * scale).rounded()), 1), max(Int((points.height * scale).rounded()), 1)) }
        /// What is drawn, in pixels.
        var drawn: (Int, Int, CGFloat) {
            let (w, h) = pixels, by = wish.preview == true ? min(Surfaces.preview / Double(w), 1) : 1
            return (max(Int(Double(w) * by), 1), max(Int(Double(h) * by), 1), scale * by)
        }
        var began = CACurrentMediaTime()
        var name: String { String(id.uuidString.prefix(4)) }

        func set(_ seconds: Double, _ change: () -> Void) {
            CATransaction.begin()
            CATransaction.setAnimationDuration(seconds)
            CATransaction.setDisableActions(seconds == 0)
            change()
            CATransaction.commit()
        }
        func rest(on s: IOSurface) {
            still = s
            set(0) { root.contents = s }
            set(ScenePicture.fade) { metal?.opacity = 0 }
        }
        func gone() {
            set(0) { root.sublayers = nil }
            metal = nil
        }
        func back() -> CAMetalLayer {
            began = CACurrentMediaTime()
            return layer()
        }
        /// A new layer, not to be seen until something has been drawn to it: until then there is the still or the tile's picture, and not the color that fills it while the scene loads.
        func layer() -> CAMetalLayer {
            let new = Surfaces.layer()
            metal = new
            set(0) {
                new.opacity = 0
                new.frame = root.bounds
                new.contentsScale = scale
                new.colorspace = CGColorSpace(name: CGColorSpace.sRGB)
                root.sublayers = [new]
            }
            first(new, picture.frames)
            return new
        }
        private func first(_ new: CAMetalLayer, _ before: UInt64) {
            // one that is out of sight may have to wait for long
            DispatchQueue.main.asyncAfter(deadline: .now() + (CACurrentMediaTime() - began < 20 ? 0.05 : 0.5)) { [weak self] in
                guard let self, metal === new else { return }
                if picture.frames <= before { first(new, before); return }
                set(still == nil ? 0 : ScenePicture.fade) { new.opacity = 1 }
                log("\(name) drew first after \(Int((CACurrentMediaTime() - began) * 1000)) ms")
                if still == nil { return }
                DispatchQueue.main.asyncAfter(deadline: .now() + ScenePicture.fade + 0.2) { [weak self] in
                    guard let self, metal === new, new.opacity == 1 else { return }
                    still = nil
                    set(0) { self.root.contents = Surfaces.thumb(self.choice) }
                    picture.awake()
                }
            }
        }
    }
    private var all: [UUID: Surface] = [:]

    /// The app has saved settings. NEWS in ../settings.
    static let news = Notification.Name("us.alumino.everpane.settings")
    private init() {
        var token: Int32 = 0
        notify_register_dispatch(Self.news.rawValue, &token, .main) { _ in NotificationCenter.default.post(name: Self.news, object: nil) }
        for name in [Notification.Name.NSProcessInfoPowerStateDidChange, ProcessInfo.thermalStateDidChangeNotification] {
            NotificationCenter.default.addObserver(forName: name, object: nil, queue: .main) { [unowned self] _ in all.values.forEach(move) }
        }
    }

    /// The number of the layer tree that the agent is to show.
    func acquire(_ id: UUID, _ wish: Wish) -> UInt32? {
        log("acquire \(id.uuidString.prefix(4)): \(wish)")
        if let s = all[id] {
            s.end?.cancel()
            s.end = nil
            change(s, wish)
            return s.context.contextId
        }
        guard let context = CAContext.remoteContext(options: wish.display.map { ["displayId": $0] } ?? [:]), context.contextId != 0 else { log("no context"); return nil }
        let choice = Choice.named(wish.choice), s = Surface(id: id, context: context, wish: wish, choice: choice)
        s.picture = picture(s)
        all[id] = s
        context.layer = s.root
        lay(s)
        move(s)
        return context.contextId
    }
    var count: Int { all.count }
    /// For the check: what is shown in place of the scene, and whether the scene's layer is to be seen.
    func state(_ id: UUID) -> (still: IOSurface?, live: Bool) { (all[id]?.still, all[id]?.metal?.opacity == 1) }
    func dozes(_ id: UUID) -> Bool { all[id].map { $0.metal == nil } ?? false }
    func frames(_ id: UUID) -> UInt64 { all[id]?.picture.frames ?? 0 }
    func update(_ id: UUID, _ wish: Wish) {
        guard let s = all[id] else { log("update of an unknown surface \(id.uuidString.prefix(4)): \(wish)"); return }
        change(s, wish)
        log("update \(s.name): \(s.wish)")
    }
    func invalidate(_ id: UUID) {
        guard let s = all[id] else { return }
        log("invalidate \(s.name) after \(s.picture.frames) frames")
        s.picture.hide()
        let end = DispatchWorkItem { [weak self] in
            guard let self, let s = all.removeValue(forKey: id) else { return }
            s.context.layer = nil
            s.context.invalidate()
            log("gone \(s.name), \(all.count) left")
        }
        s.end = end
        // one that has not even drawn is not worth keeping: who clicks through the tiles would have them all load at once
        DispatchQueue.main.asyncAfter(deadline: .now() + (s.picture.frames == 0 && s.still == nil ? 0.3 : Self.grace), execute: end)
    }
    /// A still of a surface, as the agent wants it when it changes from one screen to another. Never nothing: that would be a grey screen.
    func snapshot(_ id: UUID?, _ reply: @escaping (IOSurface?) -> Void) {
        let s = id.flatMap { all[$0] } ?? all.values.first, began = CACurrentMediaTime()
        let (w, h) = s?.pixels ?? (2560, 1600), choice = s?.choice ?? Choice.all[0], picture = s?.picture, name = s?.name ?? "none"
        DispatchQueue.global(qos: .userInitiated).async {
            var made = picture.flatMap { p in still(width: w, height: h) { p.write(width: w, height: h, to: $0, row: $1, patience: 1) } }, from = "the scene"
            if made == nil { (made, from) = (Self.thumb(choice).flatMap { still(width: w, height: h, of: $0) }, "its file") }
            log("snapshot \(name): \(made == nil ? "NONE" : from), \(w)x\(h), \(Int((CACurrentMediaTime() - began) * 1000)) ms")
            reply(made)
        }
    }

    private func change(_ s: Surface, _ wish: Wish) {
        let (size, scale, choice) = (s.points, s.scale, s.choice.id)
        s.wish.take(wish)
        if let new = s.wish.choice, new != choice {
            s.choice = .named(new)
            s.picture = picture(s)
            s.began = CACurrentMediaTime()
            lay(s)
        } else if s.points != size || s.scale != scale { lay(s) }
        move(s)
    }
    private func picture(_ s: Surface) -> ScenePicture {
        let (c, wish) = (s.choice, s.wish), screen = wish.display.flatMap(CGDisplayCopyDisplayMode)?.refreshRate ?? 0
        return ScenePicture(c, screen: screen > 0 ? screen : 60, alone: wish.preview == true, stand: s)
    }
    /// The layers in the size that is asked for. The picture's layer gets no delegate: wgpu would take it for a view.
    private func lay(_ s: Surface) {
        CATransaction.begin()
        CATransaction.setDisableActions(true)
        s.root.frame = CGRect(origin: .zero, size: s.points)
        s.root.contents = s.still ?? Self.thumb(s.choice) as Any? // until the scene has drawn something
        s.root.contentsGravity = .resizeAspectFill
        s.root.masksToBounds = true
        s.metal?.frame = s.root.bounds
        s.metal?.contentsScale = s.scale
        CATransaction.commit()
        let metal = s.metal ?? s.layer()
        CATransaction.flush()
        let (w, h, scale) = s.drawn
        s.picture.show(in: metal, width: w, height: h, scale: scale)
    }
    /// The rules for when it moves: on the lock screen, as the screen saver and in the preview. It comes to rest on the desktop, and when power or cooling is short.
    private func move(_ s: Surface) {
        if s.end != nil { return }
        let p = ProcessInfo.processInfo, short = p.isLowPowerModeEnabled || p.thermalState.rawValue >= ProcessInfo.ThermalState.serious.rawValue
        let moving = !short && (s.wish.preview == true || ["locked", "idle"].contains(s.wish.mode))
        if s.wish.activity == "suspended" { s.picture.hide() } else { s.picture.present(moving: moving) }
        // for those who read along: what was drawn after that
        let before = s.picture.frames, state = s.wish.activity == "suspended" ? "hidden" : moving ? "moving" : "coming to rest"
        for after in [1.0, 4.0, 8.0] {
            DispatchQueue.main.asyncAfter(deadline: .now() + after) { [weak s] in
                guard let s else { return }
                log("\(s.name) \(state): \(s.picture.frames - min(before, s.picture.frames)) frames in \(Int(after)) s\(s.picture.problem.isEmpty ? "" : ", problem: \(s.picture.problem)")")
            }
        }
    }
    static func thumb(_ c: Choice) -> CGImage? {
        CGImageSourceCreateWithURL(c.thumb as CFURL, nil).flatMap { CGImageSourceCreateImageAtIndex($0, 0, nil) }
    }
}
