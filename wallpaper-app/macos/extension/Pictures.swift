import AppKit
import Metal
import os

/// Something that draws into a layer. Nobody needs a window for it.
protocol Picture: AnyObject {
    func show(in layer: CAMetalLayer, width: Int, height: Int, scale: CGFloat)
    /// In sight, moving or coming to rest.
    func present(moving: Bool)
    func hide()
    /// Writes what it shows just now as BGRA. May take `patience` seconds. Not on the main thread.
    func write(width: Int, height: Int, to: UnsafeMutablePointer<UInt8>, row: Int, patience: Float) -> Bool
    var frames: UInt64 { get }
    var problem: String { get }
}

/// A running scene: Rust and wgpu, on a thread of its own. All places that show the same one share it, as a scene takes hundreds of megabytes. Main thread, but for `write`.
private final class Shared {
    struct Place { var layer: CAMetalLayer, width, height: Int, scale: CGFloat, order: Int, visible = false, moving = false, since: UInt64? }
    private struct Weak { weak var it: Shared? }
    private static var all: [String: Weak] = [:], orders = 0
    /// The preview has one of its own: it moves while the desktop rests, and is small.
    static func named(_ c: Choice, alone: Bool) -> Shared {
        if !alone, let it = all[c.id]?.it { return it }
        let new = Shared(c)
        if !alone { all[c.id] = Weak(it: new) }
        return new
    }

    /// A scene starts to load with its first layer, and then can't be stopped. Who clicks through the tiles drops each of them sooner than this.
    private static let pause = 0.25
    /// Displays come and go together, and each change lets go of all layers for a moment.
    private static let moment = 0.05
    let player: OpaquePointer
    private var places: [ObjectIdentifier: Place] = [:], inUse: [Place] = [], begun = false, due = false
    /// The size of the picture, for `write`.
    let size = OSAllocatedUnfairLock(initialState: (0, 0))

    private init(_ c: Choice) { player = player_new(c.library!.path, c.json!.path, Choice.caches.path, c.id, 30) }
    deinit {
        // waits until the thread has let go of the layers: the agent is not to wait for that
        let (player, inUse) = (player, inUse)
        DispatchQueue.global(qos: .utility).async { withExtendedLifetime(inUse) { player_free(player) } }
    }

    func put(_ id: ObjectIdentifier, _ layer: CAMetalLayer, _ width: Int, _ height: Int, _ scale: CGFloat) {
        let old = places[id]
        if old == nil { Self.orders += 1 }
        places[id] = Place(layer: layer, width: width, height: height, scale: scale, order: old?.order ?? Self.orders, visible: old?.visible ?? false, moving: old?.moving ?? false, since: old?.since)
        arrange()
    }
    func present(_ id: ObjectIdentifier, visible: Bool, moving: Bool) {
        guard let old = places[id] else { return }
        (places[id]!.visible, places[id]!.moving) = (visible, moving)
        let seen = places.values.filter(\.visible)
        if seen.isEmpty { player_hide(player) } else {
            let now = Calendar.current.dateComponents([.hour, .minute, .second], from: Date())
            player_clock(player, Float(now.hour!) + Float(now.minute!) / 60 + Float(now.second!) / 3600)
            player_present(player, seen.contains(where: \.moving))
        }
        if old.visible != visible { arrange() }
    }
    func leave(_ id: ObjectIdentifier) {
        present(id, visible: false, moving: false)
        places[id] = nil
    }
    func frames(_ id: ObjectIdentifier) -> UInt64 { places[id]?.since.map { player_frames(player) - $0 } ?? 0 }

    private func arrange() {
        if due { return }
        due = true
        DispatchQueue.main.asyncAfter(deadline: .now() + (begun ? Self.moment : Self.pause)) { [weak self] in self?.arranged() }
    }
    /// The scene is drawn for the place with the most pixels, so none gets a picture that is too small.
    private func arranged() {
        due = false
        let now = places.values.filter(\.visible).sorted { ($1.width * $1.height, $0.order) < ($0.width * $0.height, $1.order) }
        // with nobody to see it, it keeps what it has: one of them may be back soon
        if now.isEmpty || now.elementsEqual(inUse, by: { $0.layer === $1.layer && $0.width == $1.width && $0.height == $1.height && $0.scale == $1.scale }) { return }
        begun = true
        for (id, p) in places where p.visible && p.since == nil { places[id]!.since = player_frames(player) }
        let all = now.map { ScenePlace(layer: Unmanaged.passUnretained($0.layer).toOpaque(), width: UInt32($0.width), height: UInt32($0.height), density: Float($0.scale)) }
        player_windows(player, all, all.count)
        inUse = now // and only now let go of those from before
        size.withLock { $0 = (now[0].width, now[0].height) }
        log("the scene draws \(now[0].width)x\(now[0].height)\(now.count > 1 ? ", also for " + now.dropFirst().map { "\($0.width)x\($0.height)" }.joined(separator: ", ") : "")")
    }
}

/// One place's view of a scene.
final class ScenePicture: Picture {
    private let scene: Shared
    private var id: ObjectIdentifier { ObjectIdentifier(self) }
    init(_ c: Choice, screen: Double, alone: Bool) {
        scene = .named(c, alone: alone)
        player_pace(scene.player, Float(screen))
    }
    deinit {
        let (scene, id) = (scene, id)
        if Thread.isMainThread { scene.leave(id) } else { DispatchQueue.main.async { scene.leave(id) } }
    }
    func show(in layer: CAMetalLayer, width: Int, height: Int, scale: CGFloat) { scene.put(id, layer, width, height, scale) }
    func present(moving: Bool) { scene.present(id, visible: true, moving: moving) }
    func hide() { scene.present(id, visible: false, moving: false) }
    func write(width: Int, height: Int, to: UnsafeMutablePointer<UInt8>, row: Int, patience: Float) -> Bool {
        // the picture has the shape of the largest place, and is cut to that of the others
        let (w, h) = scene.size.withLock { $0 }
        if w == 0 || abs(w * height - h * width) < max(w, h) { return player_picture(scene.player, UInt32(width), UInt32(height), to, row, patience) }
        guard let whole = still(width: w, height: h, { player_picture(self.scene.player, UInt32(w), UInt32(h), $0, $1, patience) }).flatMap(image(of:)),
              let c = bitmap(to, width, height, row) else { return false }
        fill(c, with: whole)
        return true
    }
    var frames: UInt64 { scene.frames(id) }
    var problem: String {
        var text = [CChar](repeating: 0, count: 2048)
        player_problem(scene.player, &text, text.count)
        return String(cString: text)
    }
}

/// Moving stripes with plain Metal, to tell a fault in how the system shows the layer from one in wgpu. Also finds out which clock runs without a window:
/// a display link, or else a timer. Main thread, but for `write`.
final class Pattern: NSObject, Picture, CAMetalDisplayLinkDelegate {
    private static let device = MTLCreateSystemDefaultDevice()
    private static let queue = device?.makeCommandQueue()
    private static let pipeline: MTLRenderPipelineState? = {
        let source = """
        #include <metal_stdlib>
        using namespace metal;
        struct V { float4 at [[position]]; float2 p; };
        vertex V corner(uint i [[vertex_id]]) { float2 p = float2(i << 1 & 2, i & 2); return { float4(p * 2 - 1, 0, 1), p }; }
        fragment float4 stripes(V v [[stage_in]], constant float &t [[buffer(0)]]) {
            float s = smoothstep(-.1, .1, sin((v.p.x + v.p.y * .5) * 30 - t * 2));
            return float4(mix(float3(.05, .2, .45), float3(.95, .55, .2), s * (.4 + .6 * v.p.y)), 1);
        }
        """
        let d = MTLRenderPipelineDescriptor()
        let library = try? device?.makeLibrary(source: source, options: nil)
        d.vertexFunction = library?.makeFunction(name: "corner")
        d.fragmentFunction = library?.makeFunction(name: "stripes")
        d.colorAttachments[0].pixelFormat = .bgra8Unorm
        return try? device?.makeRenderPipelineState(descriptor: d)
    }()

    private var layer: CAMetalLayer?, link: CAMetalDisplayLink?, timer: Timer?
    private var time: Float = 0, speed: Float = 0, moving = false, last = CACurrentMediaTime(), ticks = 0
    private(set) var frames: UInt64 = 0
    var problem: String { Self.pipeline == nil ? "no Metal" : "" }

    func show(in layer: CAMetalLayer, width: Int, height: Int, scale: CGFloat) {
        layer.device = Self.device
        layer.pixelFormat = .bgra8Unorm
        layer.drawableSize = CGSize(width: width, height: height)
        self.layer = layer
        draw(layer.nextDrawable())
    }
    func present(moving: Bool) {
        self.moving = moving
        guard moving, link == nil, timer == nil, let layer else { return }
        (last, ticks) = (CACurrentMediaTime(), 0)
        let link = CAMetalDisplayLink(metalLayer: layer)
        link.delegate = self
        link.preferredFrameRateRange = CAFrameRateRange(minimum: 30, maximum: 30, preferred: 30)
        link.add(to: .main, forMode: .common)
        self.link = link
        DispatchQueue.main.asyncAfter(deadline: .now() + 1) { [weak self] in
            guard let self, self.link === link else { return }
            log("display link: \(ticks) ticks in its first second")
            if ticks > 20 { return }
            stop()
            timer = Timer.scheduledTimer(withTimeInterval: 1 / 30, repeats: true) { [weak self] _ in self?.step { layer.nextDrawable() } }
        }
    }
    func hide() { (moving, speed) = (false, 0); stop() }
    private func stop() { link?.invalidate(); timer?.invalidate(); (link, timer) = (nil, nil) }
    func metalDisplayLink(_ link: CAMetalDisplayLink, needsUpdate update: CAMetalDisplayLink.Update) { ticks += 1; step { update.drawable } }
    private func step(_ drawable: () -> CAMetalDrawable?) {
        let now = CACurrentMediaTime(), dt = Float(min(now - last, 0.1))
        last = now
        speed = moving ? min(speed + dt / 0.4, 1) : max(speed - dt / 2.5, 0)
        if speed == 0 && !moving { stop(); return }
        time += dt * speed * speed * (3 - 2 * speed)
        draw(drawable())
    }
    private func draw(_ drawable: CAMetalDrawable?) {
        guard let drawable, let buffer = Self.encode(time, to: drawable.texture) else { return }
        buffer.present(drawable)
        buffer.commit()
        frames += 1
    }
    private static func encode(_ time: Float, to texture: MTLTexture) -> MTLCommandBuffer? {
        let pass = MTLRenderPassDescriptor()
        pass.colorAttachments[0].texture = texture
        pass.colorAttachments[0].loadAction = .dontCare
        guard let pipeline, let buffer = queue?.makeCommandBuffer(), let e = buffer.makeRenderCommandEncoder(descriptor: pass) else { return nil }
        var time = time
        e.setRenderPipelineState(pipeline)
        e.setFragmentBytes(&time, length: 4, index: 0)
        e.drawPrimitives(type: .triangle, vertexStart: 0, vertexCount: 3)
        e.endEncoding()
        return buffer
    }
    func write(width: Int, height: Int, to: UnsafeMutablePointer<UInt8>, row: Int, patience: Float) -> Bool {
        let d = MTLTextureDescriptor.texture2DDescriptor(pixelFormat: .bgra8Unorm, width: width, height: height, mipmapped: false)
        d.usage = .renderTarget
        d.storageMode = .shared
        guard let t = Self.device?.makeTexture(descriptor: d), let buffer = Self.encode(time, to: t) else { return false }
        buffer.commit()
        buffer.waitUntilCompleted()
        t.getBytes(to, bytesPerRow: row, from: MTLRegionMake2D(0, 0, width, height), mipmapLevel: 0)
        return true
    }
    static func thumb() -> URL? {
        let to = Choice.caches.appendingPathComponent("\(Choice.test).png"), (w, h) = (480, 300)
        if FileManager.default.fileExists(atPath: to.path) { return to }
        guard let image = still(width: w, height: h, { Pattern().write(width: w, height: h, to: $0, row: $1, patience: 1) }).flatMap(image(of:)) else { return nil }
        let png = NSBitmapImageRep(cgImage: image).representation(using: .png, properties: [:])
        return (try? png?.write(to: to)) == nil ? nil : to
    }
}

/// A surface that `fill` has written to.
func still(width: Int, height: Int, _ fill: (UnsafeMutablePointer<UInt8>, Int) -> Bool) -> IOSurface? {
    guard let s = IOSurface(properties: [.width: width, .height: height, .bytesPerElement: 4, .pixelFormat: 0x4247_5241 /* BGRA */]) else { return nil }
    s.lock(options: [], seed: nil)
    defer { s.unlock(options: [], seed: nil) }
    guard fill(s.baseAddress.assumingMemoryBound(to: UInt8.self), s.bytesPerRow) else { return nil }
    if let space = CGColorSpace(name: CGColorSpace.sRGB)?.copyPropertyList() { IOSurfaceSetValue(s, kIOSurfaceColorSpace, space) }
    return s
}
private func bitmap(_ s: IOSurface) -> CGContext? { bitmap(s.baseAddress, s.width, s.height, s.bytesPerRow) }
private func bitmap(_ to: UnsafeMutableRawPointer, _ width: Int, _ height: Int, _ row: Int) -> CGContext? {
    CGContext(data: to, width: width, height: height, bitsPerComponent: 8, bytesPerRow: row, space: CGColorSpace(name: CGColorSpace.sRGB)!,
              bitmapInfo: CGImageAlphaInfo.noneSkipFirst.rawValue | CGBitmapInfo.byteOrder32Little.rawValue)
}
func image(of s: IOSurface) -> CGImage? { bitmap(s)?.makeImage() }
/// As large as it has to be to leave no edges.
private func fill(_ c: CGContext, with image: CGImage) {
    let by = max(CGFloat(c.width) / CGFloat(image.width), CGFloat(c.height) / CGFloat(image.height)), (w, h) = (CGFloat(image.width) * by, CGFloat(image.height) * by)
    c.draw(image, in: CGRect(x: (CGFloat(c.width) - w) / 2, y: (CGFloat(c.height) - h) / 2, width: w, height: h))
}
/// A picture from a file. For when the scene has none yet.
func still(width: Int, height: Int, of image: CGImage) -> IOSurface? {
    guard let s = still(width: width, height: height, { _, _ in true }), let c = bitmap(s) else { return nil }
    s.lock(options: [], seed: nil)
    fill(c, with: image)
    s.unlock(options: [], seed: nil)
    return s
}
