set -e
perl -0pi -e 's/`--group-by`, //; s/(\| 로트 가격 매도의 손익 \|)/| `--group-by EXPR` (reg, bal) | 옮김 (compare\/full\/register\/filters-payee-exchange) | 값 순서로 묶어 묶음마다 제목 + 따로 누계. `-V` 재평가 행의 묶음 배치와 `--group-by-cumulative` 는 안 함 |\n$1/' /work/PROGRESS.md
