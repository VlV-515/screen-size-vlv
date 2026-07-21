import AppKit
import SwiftUI

final class OverlayPresenter {
    private let settings: SettingsStore
    private var panel: NSPanel?
    private var closeTask: DispatchWorkItem?

    init(settings: SettingsStore) {
        self.settings = settings
    }

    func show(action: WindowAction, screenFrame: CGRect?) {
        guard settings.showVisualOverlay else {
            return
        }
        showContent(
            glyph: action.overlayGlyph,
            title: settings.title(for: action),
            screenFrame: screenFrame
        )
    }

    func showMessage(_ title: String, screenFrame: CGRect?) {
        guard settings.showVisualOverlay else {
            return
        }
        showContent(glyph: "!", title: title, screenFrame: screenFrame)
    }

    private func showContent(glyph: String, title: String, screenFrame: CGRect?) {
        closeTask?.cancel()

        let frame = screenFrame ?? NSScreen.main?.visibleFrame ?? .zero
        let size = NSSize(width: 210, height: 210)
        let origin = NSPoint(
            x: frame.midX - size.width / 2,
            y: frame.midY - size.height / 2
        )

        let contentView = NSHostingView(rootView: OverlayView(glyph: glyph, title: title))

        let panel = NSPanel(
            contentRect: NSRect(origin: origin, size: size),
            styleMask: [.borderless, .nonactivatingPanel],
            backing: .buffered,
            defer: false
        )
        panel.backgroundColor = .clear
        panel.isOpaque = false
        panel.hasShadow = false
        panel.ignoresMouseEvents = true
        panel.level = .screenSaver
        panel.collectionBehavior = [.canJoinAllSpaces, .fullScreenAuxiliary, .ignoresCycle]
        panel.contentView = contentView
        panel.alphaValue = 0

        self.panel?.close()
        self.panel = panel

        panel.orderFrontRegardless()
        NSAnimationContext.runAnimationGroup { context in
            context.duration = 0.12
            panel.animator().alphaValue = 1
        }

        let task = DispatchWorkItem { [weak self, weak panel] in
            guard let panel else {
                return
            }

            NSAnimationContext.runAnimationGroup { context in
                context.duration = 0.22
                panel.animator().alphaValue = 0
            } completionHandler: {
                panel.close()
                if self?.panel === panel {
                    self?.panel = nil
                }
            }
        }
        closeTask = task
        DispatchQueue.main.asyncAfter(deadline: .now() + 0.82, execute: task)
    }
}

private struct OverlayView: View {
    let glyph: String
    let title: String

    var body: some View {
        VStack(spacing: 16) {
            ZStack {
                RoundedRectangle(cornerRadius: 10)
                    .stroke(.white, lineWidth: 6)
                    .frame(width: 108, height: 88)
                    .shadow(color: .black.opacity(0.45), radius: 2, y: 2)

                Text(glyph)
                    .font(.system(size: glyph.contains("\n") ? 31 : 58, weight: .black, design: .rounded))
                    .foregroundStyle(.white)
                    .multilineTextAlignment(.center)
                    .lineSpacing(-8)
                    .shadow(color: .black.opacity(0.45), radius: 2, y: 2)
            }

            Text(title)
                .font(.system(size: 24, weight: .medium))
                .foregroundStyle(.white)
                .lineLimit(1)
                .minimumScaleFactor(0.72)
                .shadow(color: .black.opacity(0.5), radius: 2, y: 1)
        }
        .frame(width: 210, height: 210)
        .background(
            RoundedRectangle(cornerRadius: 18)
                .fill(.black.opacity(0.74))
        )
    }
}
