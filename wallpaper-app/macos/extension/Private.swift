import AppKit
import IOSurface
import os

/// What `log show --predicate 'subsystem == "us.alumino.everpane.trial"'` shows.
private let logger = Logger(subsystem: "us.alumino.everpane.trial", category: "wallpaper")
func log(_ text: String) { logger.notice("\(text, privacy: .public)") }

/// The private classes that the agent and the extension pass to each other. Their names and the protocol come from the framework itself, at run time.
/// How they are made and read was worked out by others: see README.md.
enum Private {
    static let framework = "/System/Library/PrivateFrameworks/WallpaperExtensionKit.framework/WallpaperExtensionKit"
    private(set) static var called: Protocol?, calls: Protocol?

    /// Loads the framework. False if this macOS lacks something the extension needs, and then no connection is taken.
    static func load() -> Bool {
        guard dlopen(framework, RTLD_NOW) != nil else { log("no WallpaperExtensionKit: \(String(cString: dlerror()))"); return false }
        called = objc_getProtocol("WallpaperExtensionKit.WallpaperExtensionXPCProtocol")
        calls = objc_getProtocol("WallpaperExtensionKit.WallpaperExtensionProxyXPCProtocol")
        guard let called, calls != nil else { log("the protocol has another name"); return false }
        let missing = ["WallpaperRemoteContextXPC", "WallpaperSnapshotXPC", "WallpaperSettingsViewModelsXPC"].filter { (name: String) in objc_getClass(name) == nil }
        var count: UInt32 = 0
        let all = protocol_copyMethodDescriptionList(called, true, true, &count)
        defer { free(all) }
        let unknown = (0..<Int(count)).compactMap { all?[$0].name }.filter { !Agent.instancesRespond(to: $0) }
        if !missing.isEmpty || !unknown.isEmpty { log("missing classes \(missing), calls without an answer \(unknown.map(NSStringFromSelector))") }
        return missing.isEmpty && unknown.isEmpty
    }

    /// An object of the system's class `name` with its one variable set. They have no initializer that can be called.
    private static func make<T>(_ name: String, _ variable: String, _ value: T) -> NSObject? {
        guard let type = objc_getClass(name) as? NSObject.Type, let at = class_getInstanceVariable(type, variable).map(ivar_getOffset),
              at + MemoryLayout<T>.size <= class_getInstanceSize(type), let object = class_createInstance(type, 0) as? NSObject else { return nil }
        Unmanaged.passUnretained(object).toOpaque().storeBytes(of: value, toByteOffset: at, as: T.self)
        return object
    }
    static func context(_ id: UInt32) -> NSObject? { make("WallpaperRemoteContextXPC", "box", id) }
    /// The object owns the surface from then on.
    static func snapshot(_ surface: IOSurface) -> NSObject? {
        let owned = Unmanaged.passRetained(surface)
        guard let made = make("WallpaperSnapshotXPC", "rawValue", owned.toOpaque()) else { owned.release(); return nil }
        return made
    }
    /// The tiles, from a description with the same keys as the system's own.
    static func tiles(_ value: Value) -> NSObject? {
        guard let type = objc_getClass("WallpaperSettingsViewModelsXPC") as? AnyClass,
              let data = try? NSKeyedArchiver.archivedData(withRootObject: Archived(value), requiringSecureCoding: false),
              let reader = try? NSKeyedUnarchiver(forReadingFrom: data) else { return nil }
        reader.requiresSecureCoding = false // it has never left this function
        reader.setClass(type, forClassName: "ScenesArchived")
        defer { reader.finishDecoding() }
        return reader.decodeObject(forKey: NSKeyedArchiveRootObjectKey) as? NSObject
    }
    @objc(ScenesArchived) private final class Archived: NSObject, NSCoding {
        let value: Value
        init(_ value: Value) { self.value = value }
        required init?(coder: NSCoder) { nil }
        func encode(with coder: NSCoder) {
            do { try (coder as? NSKeyedArchiver)?.encodeEncodable(value, forKey: "WallpaperSettingsViewModels") } catch { log("tiles: \(error)") }
        }
    }
}

/// Anything that can be encoded, written as a literal.
enum Value: Encodable, ExpressibleByStringLiteral, ExpressibleByBooleanLiteral, ExpressibleByIntegerLiteral, ExpressibleByArrayLiteral, ExpressibleByDictionaryLiteral {
    case text(String), yes(Bool), number(Int), url(URL), data(Data), list([Value]), record([(String, Value)])
    init(stringLiteral v: String) { self = .text(v) }
    init(booleanLiteral v: Bool) { self = .yes(v) }
    init(integerLiteral v: Int) { self = .number(v) }
    init(arrayLiteral v: Value...) { self = .list(v) }
    init(dictionaryLiteral v: (String, Value)...) { self = .record(v) }
    private struct Label: CodingKey {
        var stringValue: String
        var intValue: Int? { nil }
        init(_ s: String) { stringValue = s }
        init?(stringValue s: String) { stringValue = s }
        init?(intValue: Int) { nil }
    }
    func encode(to encoder: Encoder) throws {
        func one(_ v: some Encodable) throws { var c = encoder.singleValueContainer(); try c.encode(v) }
        switch self {
        case .text(let v): try one(v)
        case .yes(let v): try one(v)
        case .number(let v): try one(v)
        case .url(let v): try one(v)
        case .data(let v): try one(v)
        case .list(let all): var c = encoder.unkeyedContainer(); for v in all { try c.encode(v) }
        case .record(let all): var c = encoder.container(keyedBy: Label.self); for (k, v) in all { try c.encode(v, forKey: Label(k)) }
        }
    }
}

/// Reads the agent's requests, which are Swift types without a public description.
enum Read {
    /// The first value called `label`, at any depth. Near ones first.
    static func field(_ label: String, in value: Any) -> Any? {
        var level = [value]
        for _ in 0..<9 where !level.isEmpty {
            let children = level.flatMap { Mirror(reflecting: $0).children }
            if let found = children.first(where: { $0.label == label }) { return found.value }
            level = children.map(\.value)
        }
        return nil
    }
    static func uuid(_ value: Any, depth: Int = 0) -> UUID? {
        if let id = value as? UUID { return id }
        return depth > 8 ? nil : Mirror(reflecting: value).children.lazy.compactMap { uuid($0.value, depth: depth + 1) }.first
    }
    /// `.locked` and `.suspended(why)` as "locked" and "suspended".
    static func name(_ value: Any) -> String {
        let m = Mirror(reflecting: value)
        if m.displayStyle == .optional { return m.children.first.map { name($0.value) } ?? "none" }
        return m.children.first?.label ?? "\(value)"
    }
}

/// On macOS 27 Metal keeps a database of the shaders a process uses, with a lock on a file for as long as the process lives. A process that is suspended with such a lock
/// is killed, and the agent does not start the extension again. With a plain file where the database would go, Metal does without. Has to come before anything uses Metal.
func keepMetalFromLocking() {
    var path = [CChar](repeating: 0, count: Int(PATH_MAX))
    guard confstr(_CS_DARWIN_USER_CACHE_DIR, &path, path.count) > 0, let id = Bundle.main.bundleIdentifier else { return }
    let file = URL(fileURLWithPath: String(cString: path)).appendingPathComponent("\(id)/com.apple.metal/archiveUsage.db"), files = FileManager.default
    var folder: ObjCBool = false
    if files.fileExists(atPath: file.path, isDirectory: &folder) {
        if !folder.boolValue { return }
        try? files.removeItem(at: file) // the extension's own, from a start without this
    }
    try? files.createDirectory(at: file.deletingLastPathComponent(), withIntermediateDirectories: true)
    log("Metal's database kept away: \(files.createFile(atPath: file.path, contents: nil, attributes: [.posixPermissions: 0o444]))")
}
