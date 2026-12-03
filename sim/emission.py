"""§12.3 derivation. R_y = 1,522,069 * (5/8)^y, times 262,800 blocks."""
from fractions import Fraction

R0 = 1_522_069
K = Fraction(5, 8)
BLOCKS = 262_800
PAPER_TOTAL = 964_940_762_634
PAPER_ISSUED = (
    400_000_000_000,
    249_999_833_250,
    156_249_895_781,
    97_656_184_863,
    61_035_115_540,
)


def node_reward(year: int) -> int:
    """Per-block subsidy. Matches `block_reward`: floor(previous * 5 / 8) each year."""
    reward = R0
    for _ in range(year):
        reward = reward * 5 // 8
    return reward


def node_issued(year: int) -> int:
    return node_reward(year) * BLOCKS


def row(year: int) -> Fraction:
    return R0 * (K ** year) * BLOCKS


def main() -> None:
    rows = [row(y) for y in range(5)]
    floored = [int(r) for r in rows]
    summed = int(sum(rows))
    printed = sum(PAPER_ISSUED)
    issued = [node_issued(y) for y in range(5)]
    if summed != PAPER_TOTAL or sum(floored) != PAPER_TOTAL - 1:
        raise SystemExit(f"emission drifted: floor-sum {summed} year-floors {sum(floored)}")
    if issued[0] != floored[0] or issued[1] == floored[1]:
        raise SystemExit(f"node schedule drifted: {issued}")
    print(f"floor each year {sum(floored)}")
    print(f"floor of sum {summed}")
    print(f"paper total {PAPER_TOTAL}")
    print(f"printed column sum {printed}")
    print(f"node issued sum {sum(issued)}")
    for y, exact in enumerate(rows):
        print(
            f"year {y + 1} floor {int(exact)} node {issued[y]} printed {PAPER_ISSUED[y]}"
        )


if __name__ == "__main__":
    main()
