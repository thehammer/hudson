import Foundation

/// Judges whether a split *actually* landed where it was asked to land, and
/// what the caller should do about it.
///
/// `RatioSolver` answers "where should the dividers go"; this answers the
/// question nobody was asking before: "did they go there?". A split view is
/// free to clamp a divider position it is given and says nothing about having
/// done so, so a renderer that reports success regardless certifies a split
/// that collapsed. For example, a requested `[0.5, 0.5]` that lands at
/// `0.98 / 0.02` leaves one region a few points wide, and if that is read as
/// applied the renderer drops its pending ratios and never retries.
///
/// The renderer measures; this type only judges.
public enum RatioApplicationAudit {

    /// Per-child tolerance in ratio units (percentage points / 100).
    ///
    /// Chosen against measurements, from both ends.
    ///
    /// **The failures it must catch.** A collapse such as `0.98 / 0.02`
    /// against a requested `0.5 / 0.5` is about 48 percentage points out on
    /// each child. Any genuinely unusable region is in this range: even a
    /// pane at 200 points of an 880-point share is 39 points out.
    ///
    /// **The noise it must tolerate.** A split view may land a roughly
    /// *constant* distance short whatever ratio it is handed (measured at
    /// about 44 points in an 810-point split). A constant absolute error is a
    /// *variable* ratio error: 44 points is 5.4 percentage points of an
    /// 810-point split but only 2.4 of an 1810-point one. A tolerance of 5
    /// points is therefore satisfiable on a large display and unsatisfiable
    /// in a small window.
    ///
    /// Ten points sits an order of magnitude below every real failure and
    /// about 1.6x above the worst observed noise, with nothing measured in
    /// between. Do not tighten it below about 7 while such an offset exists,
    /// or a small-window check can never conclude.
    public static let defaultTolerance: Double = 0.10

    /// How much a child's achieved share must move between two layout passes
    /// to count as "the layout is still settling" rather than "the same
    /// result twice".
    ///
    /// A tenth of a percentage point. Large enough to absorb the
    /// floating-point noise of dividing pixel extents by their sum, small
    /// enough that any real movement (the smallest useful step is a whole
    /// point) reads as movement. This is deliberately *not* a tolerance on
    /// correctness; it only decides whether to keep trying.
    public static let convergenceEpsilon: Double = 0.001

    /// The `worstDelta` reported for a comparison that could not be made at
    /// all (see `outcome`). One whole unit is the largest a per-child delta
    /// can ever be, so it reads correctly in a log line and can never be
    /// mistaken for a near miss.
    private static let unverifiableDelta: Double = 1.0

    /// How far the achieved split is from the requested one.
    public enum Outcome: Equatable, Sendable {
        case applied
        case missed(worstDelta: Double)
    }

    /// Compares a requested ratio set against what the split actually
    /// achieved.
    ///
    /// The comparison is **per child, not aggregate**. A mean or a sum would
    /// let one collapsed child hide behind its well-placed siblings, which is
    /// the shape of the defect this type exists for.
    ///
    /// The tolerance boundary is inclusive: a delta exactly equal to
    /// `tolerance` is applied, strictly greater is a miss.
    ///
    /// A shape that cannot be compared (mismatched child counts, or no
    /// children at all) is **never** `.applied`. There is no evidence the
    /// ratios were applied, and reporting "no evidence" as "applied" is the
    /// original defect in miniature. A caller retrying is harmless as long as
    /// it only audits a split that already has a real size and real children.
    public static func outcome(requested: [Double],
                               achieved: [Double],
                               tolerance: Double = defaultTolerance) -> Outcome {
        guard !requested.isEmpty, requested.count == achieved.count else {
            return .missed(worstDelta: unverifiableDelta)
        }
        let worst = zip(requested, achieved).map { abs($0 - $1) }.max() ?? 0
        return worst <= tolerance ? .applied : .missed(worstDelta: worst)
    }

    /// What a renderer's layout pass should do next.
    public enum Progress: Equatable, Sendable {
        /// The split landed within tolerance. Stop.
        case applied
        /// It did not land, but the layout is still moving. Try again on the
        /// next pass.
        case retry
        /// It did not land, and this pass achieved the same thing the last
        /// one did: the layout has settled somewhere other than where it was
        /// asked to. Stop, and say so once.
        case converged(worstDelta: Double)
    }

    /// The anti-spin rule.
    ///
    /// A split whose children genuinely cannot reach the requested ratio (a
    /// real minimum-width floor) would otherwise re-apply on every layout pass
    /// forever. The stop condition is **two consecutive passes achieving the
    /// same out-of-tolerance result**: "the layout has converged somewhere
    /// else", which is a different fact from "not settled yet".
    ///
    /// Deliberately *not* an attempt counter. A window resize legitimately
    /// drives many layout passes, and a fixed cap would silently reintroduce
    /// the collapse at whatever window size needed more passes than the cap
    /// allowed.
    ///
    /// `tolerance` and `convergenceEpsilon` default to the constants of the same
    /// names.
    ///
    /// The tolerance check runs **before** the sameness check: a pass that
    /// landed is a success whatever the history. Reversing that order would
    /// make a recovering split give up on the very pass it succeeded on.
    public static func progress(requested: [Double],
                                achieved: [Double],
                                previousAchieved: [Double]?,
                                tolerance: Double = defaultTolerance,
                                convergenceEpsilon: Double = convergenceEpsilon) -> Progress {
        guard case .missed(let worst) = outcome(
            requested: requested, achieved: achieved, tolerance: tolerance
        ) else {
            return .applied
        }
        guard let previous = previousAchieved, isSettled(achieved, previous, epsilon: convergenceEpsilon) else {
            return .retry
        }
        return .converged(worstDelta: worst)
    }

    /// Whether two consecutive passes achieved the same thing. Sameness is
    /// all-children-agree: one child still moving means the split still is.
    /// A change in child count is movement too: a tabs region gaining a child
    /// mid-flight is not "the same result twice".
    private static func isSettled(_ achieved: [Double], _ previous: [Double], epsilon: Double) -> Bool {
        guard achieved.count == previous.count else { return false }
        return zip(achieved, previous).allSatisfy { abs($0 - $1) <= epsilon }
    }
}
