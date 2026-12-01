import CoreGraphics
import Foundation

guard CommandLine.arguments.count == 2, let process = Int(CommandLine.arguments[1]) else {
    fatalError("Usage: macos-window-list isolated-process-id")
}
let windows = CGWindowListCopyWindowInfo([.excludeDesktopElements], kCGNullWindowID) as? [[String: Any]] ?? []
let selected = windows.filter {
    ($0[kCGWindowOwnerPID as String] as? Int) == process &&
    ($0[kCGWindowName as String] as? String) == "ACORN Research Intelligence"
}
let data = try JSONSerialization.data(withJSONObject: selected, options: [.sortedKeys])
FileHandle.standardOutput.write(data)
