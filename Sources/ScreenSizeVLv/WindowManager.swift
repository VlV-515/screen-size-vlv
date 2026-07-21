import AppKit
import ApplicationServices

enum AccessibilityPermission {
    static var isTrusted: Bool {
        AXIsProcessTrusted()
    }

    static func request() {
        let options = [kAXTrustedCheckOptionPrompt.takeRetainedValue() as String: true] as CFDictionary
        AXIsProcessTrustedWithOptions(options)
    }
}

final class WindowManager {
    private var lastNonSelfApplication: NSRunningApplication?

    init() {
        NSWorkspace.shared.notificationCenter.addObserver(
            self,
            selector: #selector(applicationDidActivate(_:)),
            name: NSWorkspace.didActivateApplicationNotification,
            object: nil
        )
    }

    deinit {
        NSWorkspace.shared.notificationCenter.removeObserver(self)
    }

    func perform(_ action: WindowAction, centerConfiguration: CenterConfiguration) -> Result<CGRect, WindowManagerError> {
        guard AccessibilityPermission.isTrusted else {
            AccessibilityPermission.request()
            return .failure(.accessibilityRequired)
        }

        guard let application = targetApplication() else {
            return .failure(.noTargetApplication)
        }

        let appElement = AXUIElementCreateApplication(application.processIdentifier)
        guard let window = focusedWindow(from: appElement) else {
            return .failure(.noTargetWindow)
        }

        guard let currentFrame = readFrame(of: window),
              let screen = screen(containing: currentFrame) else {
            return .failure(.cannotReadWindowFrame)
        }

        let targetFrame = frame(
            for: action,
            in: screen.visibleFrame,
            currentFrame: currentFrame,
            centerConfiguration: centerConfiguration
        )
        guard set(frame: targetFrame, on: window) else {
            return .failure(.cannotMoveWindow)
        }

        return .success(screen.visibleFrame)
    }

    @objc private func applicationDidActivate(_ notification: Notification) {
        guard let application = notification.userInfo?[NSWorkspace.applicationUserInfoKey] as? NSRunningApplication,
              application.processIdentifier != ProcessInfo.processInfo.processIdentifier else {
            return
        }
        lastNonSelfApplication = application
    }

    private func targetApplication() -> NSRunningApplication? {
        if let frontmost = NSWorkspace.shared.frontmostApplication,
           frontmost.processIdentifier != ProcessInfo.processInfo.processIdentifier {
            return frontmost
        }

        return lastNonSelfApplication
    }

    private func focusedWindow(from appElement: AXUIElement) -> AXUIElement? {
        var value: CFTypeRef?
        let focusedStatus = AXUIElementCopyAttributeValue(
            appElement,
            kAXFocusedWindowAttribute as CFString,
            &value
        )

        if focusedStatus == .success, let window = value {
            return (window as! AXUIElement)
        }

        let windowsStatus = AXUIElementCopyAttributeValue(
            appElement,
            kAXWindowsAttribute as CFString,
            &value
        )

        guard windowsStatus == .success,
              let windows = value as? [AXUIElement] else {
            return nil
        }

        return windows.first
    }

    private func readFrame(of window: AXUIElement) -> CGRect? {
        var positionValue: CFTypeRef?
        var sizeValue: CFTypeRef?

        guard AXUIElementCopyAttributeValue(window, kAXPositionAttribute as CFString, &positionValue) == .success,
              AXUIElementCopyAttributeValue(window, kAXSizeAttribute as CFString, &sizeValue) == .success,
              let position = positionValue,
              let size = sizeValue else {
            return nil
        }

        var point = CGPoint.zero
        var dimensions = CGSize.zero

        guard AXValueGetValue(position as! AXValue, .cgPoint, &point),
              AXValueGetValue(size as! AXValue, .cgSize, &dimensions) else {
            return nil
        }

        return CGRect(origin: point, size: dimensions)
    }

    private func set(frame: CGRect, on window: AXUIElement) -> Bool {
        var origin = frame.origin
        var size = frame.size

        guard let position = AXValueCreate(.cgPoint, &origin),
              let dimensions = AXValueCreate(.cgSize, &size) else {
            return false
        }

        let positionStatus = AXUIElementSetAttributeValue(
            window,
            kAXPositionAttribute as CFString,
            position
        )
        let sizeStatus = AXUIElementSetAttributeValue(
            window,
            kAXSizeAttribute as CFString,
            dimensions
        )

        return positionStatus == .success && sizeStatus == .success
    }

    private func screen(containing frame: CGRect) -> NSScreen? {
        let center = CGPoint(x: frame.midX, y: frame.midY)
        return NSScreen.screens.first { screen in
            screen.frame.contains(center)
        } ?? NSScreen.main
    }

    private func frame(
        for action: WindowAction,
        in visibleFrame: CGRect,
        currentFrame: CGRect,
        centerConfiguration: CenterConfiguration
    ) -> CGRect {
        switch action {
        case .left:
            return CGRect(
                x: visibleFrame.minX,
                y: visibleFrame.minY,
                width: visibleFrame.width / 2,
                height: visibleFrame.height
            ).integral
        case .right:
            return CGRect(
                x: visibleFrame.midX,
                y: visibleFrame.minY,
                width: visibleFrame.width / 2,
                height: visibleFrame.height
            ).integral
        case .center:
            let targetSize = centerSize(
                currentSize: currentFrame.size,
                visibleSize: visibleFrame.size,
                configuration: centerConfiguration
            )
            return CGRect(
                x: visibleFrame.midX - targetSize.width / 2,
                y: visibleFrame.midY - targetSize.height / 2,
                width: targetSize.width,
                height: targetSize.height
            ).integral
        case .fullScreen:
            return visibleFrame.integral
        }
    }

    private func centerSize(
        currentSize: CGSize,
        visibleSize: CGSize,
        configuration: CenterConfiguration
    ) -> CGSize {
        guard configuration.resizesWindow else {
            return CGSize(
                width: min(currentSize.width, visibleSize.width),
                height: min(currentSize.height, visibleSize.height)
            )
        }

        switch configuration.mode {
        case .absolute:
            return CGSize(
                width: min(configuration.absoluteWidth, visibleSize.width),
                height: min(configuration.absoluteHeight, visibleSize.height)
            )
        case .relative:
            return CGSize(
                width: visibleSize.width * configuration.relativeWidthPercent / 100,
                height: visibleSize.height * configuration.relativeHeightPercent / 100
            )
        }
    }
}
