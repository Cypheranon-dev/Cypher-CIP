# Emission derivation

Source of truth: §12.2, \(R_y = 1{,}522{,}069 \times (5/8)^y\), times 262,800 blocks. Run `python3 sim/emission.py`.

| Year | Floor of the product | Node pays | Printed in §12.3 |
| --- | --- | --- | --- |
| 1 | 399,999,733,200 | 399,999,733,200 | 400,000,000,000 |
| 2 | 249,999,833,250 | 249,999,800,400 | 249,999,833,250 |
| 3 | 156,249,895,781 | 156,249,842,400 | 156,249,895,781 |
| 4 | 97,656,184,863 | 97,655,954,400 | 97,656,184,863 |
| 5 | 61,035,115,539 | 61,034,774,400 | 61,035,115,540 |

The node pays `blocks * floor(previous_per_block * 5 / 8)`. That is not the floor of the yearly product, and it is not the printed §12.3 column. Year 1 of the paper is 266,800 above the product. Year 5 of the paper is one above the floor. Cite `block_reward`, not the printed column.
