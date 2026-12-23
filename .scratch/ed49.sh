set -e
perl -0pi -e 's/(\| 로트 가격 매도의 손익 \|)/| bal `--unrealized` -V\/-X | 옮김 (compare\/full\/balance\/lot-gain) | (환산한 전체 값 − 각 게시물의 비용(없으면 금액)을 그 거래일 시세로 환산한 합)의 부호를 바꾼 금액이 `Equity:Unrealized Gains`(양수일 때) 또는 `Losses` 게시물로 들어감. `cleared` 의 빈 칸 처리와 `-S total` 정렬은 다름 |\n| flat + depth, `bal -P` | 옮김 | --flat 에서 깊이로 잘려 자식 줄이 없는 계정은 하위 합계를 보임. 잔액에서 `--by-payee` 는 아무것도 안 찍음 |\n$1/' /work/PROGRESS.md
