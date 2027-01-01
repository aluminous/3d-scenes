import AppKit

/// Only there because an extension has to come inside an app. Opens the place where the wallpaper is chosen.
@main enum App {
    static func main() {
        NSWorkspace.shared.open(URL(string: "x-apple.systempreferences:com.apple.Wallpaper-Settings.extension")!)
    }
}
