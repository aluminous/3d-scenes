import AppKit

/// What there is to choose in System Settings: a scene for each library that build.sh put in.
struct Choice {
    let id, name, about: String
    let thumb, library, json: URL

    static let all: [Choice] = {
        let inside = Bundle.main.bundleURL.appendingPathComponent("Contents")
        let files = (try? FileManager.default.contentsOfDirectory(at: inside.appendingPathComponent("Frameworks"), includingPropertiesForKeys: nil)) ?? []
        let scenes = files.filter { $0.pathExtension == "dylib" }.map { library -> Choice in
            let id = library.deletingPathExtension().lastPathComponent, json = inside.appendingPathComponent("Resources/\(id).json")
            let read = (try? Data(contentsOf: json)).flatMap { try? JSONSerialization.jsonObject(with: $0) } as? [String: Any]
            return Choice(id: id, name: read?["name"] as? String ?? id, about: read?["about"] as? String ?? "", thumb: inside.appendingPathComponent("Resources/\(id).jpg"), library: library, json: json)
        }
        return scenes.sorted { $0.name < $1.name }
    }()
    static func named(_ id: String?) -> Choice { all.first { $0.id == id } ?? all[0] }

    /// Somewhere to write. The extension's own container.
    static let caches: URL = {
        let to = URL(fileURLWithPath: NSHomeDirectory()).appendingPathComponent("Library/Caches/scenes")
        try? FileManager.default.createDirectory(at: to, withIntermediateDirectories: true)
        return to
    }()

    /// What the app has saved for the wallpaper, a file per scene. The app is not in a sandbox, so this is in the user's own home folder, which NSHomeDirectory does not give here.
    /// The same as KEPT and WALLPAPER in ../settings. Wallpaper.entitlements has it, too.
    static var saved: URL = {
        let home = getpwuid(getuid()).map { String(cString: $0.pointee.pw_dir) } ?? NSHomeDirectory()
        return URL(fileURLWithPath: home).appendingPathComponent("Library/Application Support/us.alumino.everpane/wallpaper")
    }()
    var settings: URL { Self.saved.appendingPathComponent("\(id).json") }

    static func tiles() -> NSObject? {
        let me = Bundle.main.bundleIdentifier ?? "", none: Value = ["none": [:] as Value]
        let items = all.enumerated().map { i, c -> Value in
            let id: Value = ["id": .text(c.id), "descriptor": ["provider": .text(me), "identifier": .text(c.id), "files": [], "configuration": .data(Data(c.id.utf8))]]
            let picture: Value = ["image": ["url": .url(c.thumb)]]
            return ["id": id, "localizedName": .text(c.name), "thumbnail": picture, "contentBadge": none, "showInTopLevel": true, "sortOrder": .number(i), "disposability": none,
                    "choice": ["id": id, "provider": .text(me), "identifier": .text(c.id), "name": .text(c.name), "localizedDescription": .text(c.about), "thumbnail": picture, "isDownloaded": true, "options": []]]
        }
        let group: Value = ["id": ["id": "scenes"], "items": .list(items), "localizedName": "Everpane", "disposability": none, "sortOrder": -100, "sortID": ["id": "com.apple.wallpaper.aerials"], "shouldHideItemLabels": false]
        let model: Value = ["groups": [group], "refreshPolicy": ["default": [:] as Value], "isModificationDisabled": false]
        return Private.tiles(["desktop": model, "screenSaver": model])
    }
}
