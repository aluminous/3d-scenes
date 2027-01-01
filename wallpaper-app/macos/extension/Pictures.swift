import AppKit
import Metal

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

/// A scene: Rust and wgpu, on a thread of its own.
final class ScenePicture: Picture {
    private let player: OpaquePointer
    private var layer: CAMetalLayer? // the thread draws to it, so it has to outlive that
    init(_ c: Choice, screen: Double, fps: Float = 30) {
        player = player_new(c.library!.path, c.json!.path, Choice.caches.path, c.id, fps)
        player_pace(player, Float(screen))
    }
    deinit {
        // waits until the thread has let go of the layer: the agent is not to wait for that
        let (player, layer) = (player, layer)
        DispatchQueue.global(qos: .utility).async { withExtendedLifetime(layer) { player_free(player) } }
    }
    /// A scene starts to load with its first layer, and then can't be stopped. Who clicks through the tiles drops each of them sooner than this.
    private static let pause = 0.25
    private var begun = false, next: (() -> Void)?
    func show(in layer: CAMetalLayer, width: Int, height: Int, scale: CGFloat) {
        next = { [unowned self] in
            player_window(player, layer, UInt32(width), UInt32(height), Float(scale))
            self.layer = layer
        }
        if begun { next!(); next = nil; return }
        DispatchQueue.main.asyncAfter(deadline: .now() + Self.pause) { [weak self] in
            guard let self, let next else { return }
            (begun, self.next) = (true, nil)
            next()
        }
    }
    func present(moving: Bool) {
        let now = Calendar.current.dateComponents([.hour, .minute, .second], from: Date())
        player_clock(player, Float(now.hour!) + Float(now.minute!) / 60 + Float(now.second!) / 3600)
        player_present(player, moving)
    }
    func hide() { player_hide(player) }
    func write(width: Int, height: Int, to: UnsafeMutablePointer<UInt8>, row: Int, patience: Float) -> Bool { player_picture(player, UInt32(width), UInt32(height), to, row, patience) }
    var frames: UInt64 { player_frames(player) }
    var problem: String {
        var text = [CChar](repeating: 0, count: 2048)
        player_problem(player, &text, text.count)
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
private func bitmap(_ s: IOSurface) -> CGContext? {
    CGContext(data: s.baseAddress, width: s.width, height: s.height, bitsPerComponent: 8, bytesPerRow: s.bytesPerRow, space: CGColorSpace(name: CGColorSpace.sRGB)!,
              bitmapInfo: CGImageAlphaInfo.noneSkipFirst.rawValue | CGBitmapInfo.byteOrder32Little.rawValue)
}
func image(of s: IOSurface) -> CGImage? { bitmap(s)?.makeImage() }
/// A picture from a file, as large as it has to be to leave no edges. For when the scene has none yet.
func still(width: Int, height: Int, of image: CGImage) -> IOSurface? {
    guard let s = still(width: width, height: height, { _, _ in true }), let c = bitmap(s) else { return nil }
    let by = max(CGFloat(width) / CGFloat(image.width), CGFloat(height) / CGFloat(image.height)), (w, h) = (CGFloat(image.width) * by, CGFloat(image.height) * by)
    s.lock(options: [], seed: nil)
    c.draw(image, in: CGRect(x: (CGFloat(width) - w) / 2, y: (CGFloat(height) - h) / 2, width: w, height: h))
    s.unlock(options: [], seed: nil)
    return s
}
