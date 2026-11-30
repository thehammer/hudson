import SwiftUI
import Hudson

/// A horizontal strip of tabs, with an optional caption beneath it.
///
/// It takes one region's entries rather than being a singleton, so a host's
/// compact presentation (one strip for the whole tree) and each tabbed region
/// of the wide one share it.
public struct TabStrip: View {
    @Environment(\.containerStyle) private var style

    public let entries: [TabPlanEntry]
    public let frontmostPaneId: String
    /// A one-line caption beneath the strip. `nil` or empty draws nothing.
    public let caption: String?
    public let isUnread: (String) -> Bool
    public let onSelect: (String) -> Void

    public init(
        entries: [TabPlanEntry],
        frontmostPaneId: String,
        caption: String? = nil,
        isUnread: @escaping (String) -> Bool,
        onSelect: @escaping (String) -> Void
    ) {
        self.entries = entries
        self.frontmostPaneId = frontmostPaneId
        self.caption = caption
        self.isUnread = isUnread
        self.onSelect = onSelect
    }

    public var body: some View {
        VStack(alignment: .leading, spacing: 0) {
            ScrollView(.horizontal, showsIndicators: false) {
                HStack(spacing: 0) {
                    ForEach(entries, id: \.paneId) { entry in
                        tabButton(entry)
                    }
                }
            }

            if let caption, !caption.isEmpty {
                Text(caption)
                    .font(style.captionFont)
                    .foregroundStyle(style.captionColor)
                    .lineLimit(1)
                    .truncationMode(.tail)
                    .padding(.horizontal, 12)
                    .padding(.bottom, 4)
            }
        }
        .background(style.chromeBackground ?? AnyShapeStyle(.bar))
    }

    private func tabButton(_ entry: TabPlanEntry) -> some View {
        let selected = entry.paneId == frontmostPaneId
        let unread = isUnread(entry.paneId)
        return Button {
            onSelect(entry.paneId)
        } label: {
            HStack(spacing: 4) {
                Text(entry.label)
                    .font(selected ? style.selectedLabelFont : style.labelFont)
                    .lineLimit(1)
                    .foregroundStyle(selected ? style.selectedLabelColor : style.labelColor)

                // Always present and toggled by opacity: a dot appearing must
                // never reflow the strip.
                Circle()
                    .fill(style.indicatorColor)
                    .frame(width: 6, height: 6)
                    .opacity(unread ? 1 : 0)
                    .accessibilityHidden(!unread)
            }
            .padding(.horizontal, 12)
            .padding(.vertical, 8)
            .background(
                selected ? style.selectedTabBackground : Color.clear,
                ignoresSafeAreaEdges: []
            )
            // A plain button is hit only where its label draws. An unselected
            // tab's background is clear, so without this only the label's
            // glyphs would take a click, not the tab's whole padded area.
            .contentShape(Rectangle())
        }
        .buttonStyle(.plain)
    }
}
