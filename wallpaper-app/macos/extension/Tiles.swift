import AppKit

/// What there is to choose in System Settings: a scene for each library that build.sh put in, and the plain Metal test.
struct Choice {
    let id, name, about: String
    let thumb: URL?
    /// None for the Metal test.
    let library, json: URL?

    static let test = "metal-test"
    static let all: [Choice] = {
        let inside = Bundle.main.bundleURL.appendingPathComponent("Contents")
        let files = (try? FileManager.default.contentsOfDirectory(at: inside.appendingPathComponent("Frameworks"), includingPropertiesForKeys: nil)) ?? []
        let scenes = files.filter { $0.pathExtension == "dylib" }.map { library -> Choice in
            let id = library.deletingPathExtension().lastPathComponent, json = inside.appendingPathComponent("Resources/\(id).json")
            let read = (try? Data(contentsOf: json)).flatMap { try? JSONSerialization.jsonObject(with: $0) } as? [String: Any]
            return Choice(id: id, name: read?["name"] as? String ?? id, about: read?["about"] as? String ?? "", thumb: inside.appendingPathComponent("Resources/\(id).jpg"), library: library, json: json)
        }
        return scenes.sorted { $0.name < $1.name } + [Choice(id: test, name: "Metal test", about: "Moving stripes, drawn without wgpu", thumb: Pattern.thumb(), library: nil, json: nil)]
    }()
    static func named(_ id: String?) -> Choice { all.first { $0.id == id } ?? all[0] }

    /// Somewhere to write. The extension's own container.
    static let caches: URL = {
        let to = URL(fileURLWithPath: NSHomeDirectory()).appendingPathComponent("Library/Caches/scenes")
        try? FileManager.default.createDirectory(at: to, withIntermediateDirectories: true)
        return to
    }()

    static func tiles() -> NSObject? {
        let me = Bundle.main.bundleIdentifier ?? "", none: Value = ["none": [:] as Value]
        let items = all.enumerated().map { i, c -> Value in
            let id: Value = ["id": .text(c.id), "descriptor": ["provider": .text(me), "identifier": .text(c.id), "files": [], "configuration": .data(Data(c.id.utf8))]]
            let picture: Value = ["image": ["url": .url(c.thumb ?? URL(fileURLWithPath: "/"))]]
            return ["id": id, "localizedName": .text(c.name), "thumbnail": picture, "contentBadge": none, "showInTopLevel": true, "sortOrder": .number(i), "disposability": none,
                    "choice": ["id": id, "provider": .text(me), "identifier": .text(c.id), "name": .text(c.name), "localizedDescription": .text(c.about), "thumbnail": picture, "isDownloaded": true, "options": []]]
        }
        let group: Value = ["id": ["id": "scenes"], "items": .list(items), "localizedName": "3D scenes (trial)", "disposability": none, "sortOrder": -100, "sortID": ["id": "com.apple.wallpaper.aerials"], "shouldHideItemLabels": false]
        let model: Value = ["groups": [group], "refreshPolicy": ["default": [:] as Value], "isModificationDisabled": false]
        return Private.tiles(["desktop": model, "screenSaver": model])
    }
}
