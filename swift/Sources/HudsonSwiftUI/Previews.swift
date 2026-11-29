#if DEBUG
import SwiftUI
import Hudson

// Previews are for review by eye, not CI. The pane is a coloured rectangle
// labelled with its id.

private struct ToyPane: View {
    let id: String

    var body: some View {
        let hue = Double(abs(id.hashValue) % 360) / 360
        Rectangle()
            .fill(Color(hue: hue, saturation: 0.35, brightness: 0.9))
            .overlay(Text(id).font(.title3))
    }
}

private let toySelection = RegionSelection(
    frontmost: { _, available in available.first ?? "" },
    isUnread: { _, paneId in paneId == "detail" },
    caption: { $0 == "list" ? "A caption under the strip" : nil },
    select: { _, _ in }
)

private func toyTabs(_ path: String, _ ids: [String]) -> RegionNode {
    .tabbed(path: path, tabs: ids.enumerated().map { index, id in
        RegionTab(
            entry: TabPlanEntry(paneId: id, label: id, regionPath: "\(path)/t\(index)", tabIndex: index),
            content: .bare(path: "\(path)/t\(index)", paneId: id)
        )
    })
}

private func toyContainer(_ node: RegionNode) -> some View {
    RegionContainer(node: node, selection: toySelection) { ToyPane(id: $0) }
        .frame(width: 480, height: 320)
}

#Preview("Two-way split") {
    toyContainer(.split(
        direction: .horizontal,
        children: [.bare(path: "s0", paneId: "list"), .bare(path: "s1", paneId: "detail")],
        shares: [0.4, 0.6]
    ))
}

#Preview("Nested split") {
    toyContainer(.split(
        direction: .horizontal,
        children: [
            .bare(path: "s0", paneId: "list"),
            .split(
                direction: .vertical,
                children: [.bare(path: "s1/s0", paneId: "detail"), .bare(path: "s1/s1", paneId: "main")],
                shares: [0.6, 0.4]
            ),
        ],
        shares: [0.35, 0.65]
    ))
}

#Preview("Tabs inside a split") {
    toyContainer(.split(
        direction: .horizontal,
        children: [.bare(path: "s0", paneId: "main"), toyTabs("s1", ["list", "detail"])],
        shares: [0.5, 0.5]
    ))
}
#endif
