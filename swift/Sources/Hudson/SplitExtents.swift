/// The arithmetic a split container does, kept free of any UI framework so
/// it is tested on every platform.
public enum SplitExtents {

    /// The extent of each region along a split's axis.
    ///
    /// The dividers between `count` regions take `(count - 1) * dividerThickness`
    /// out of `span`; what is left is shared out by `shares`, so region `i`
    /// gets `(span - dividers) * shares[i]`. Nothing here computes a
    /// proportion: every fraction comes from the plan's shares.
    ///
    /// A region with no share (`shares` shorter than `count`) falls back to an
    /// equal division, so a shape mismatch degrades rather than collapsing a
    /// region. `layoutPlan` guarantees one share per child, so this is
    /// defensive only. A span smaller than the dividers leaves zero.
    ///
    /// - Parameter count: the number of regions; defaults to `shares.count`.
    public static func extents(
        span: Double,
        shares: [Double],
        dividerThickness: Double,
        count: Int? = nil
    ) -> [Double] {
        let regions = count ?? shares.count
        guard regions > 0 else { return [] }
        let dividers = Double(regions - 1) * dividerThickness
        let usable = max(0, span - dividers)
        let equal = 1 / Double(regions)
        return (0..<regions).map { index in
            usable * (shares.indices.contains(index) ? shares[index] : equal)
        }
    }
}
