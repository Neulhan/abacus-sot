set -e
f=/work/PROGRESS.md
perl -0pi -e 's/sot\/cases 74\/78 \(남은 것: format-precmd, generate-seed, reg-gain, reg-sort-amount\)/sot\/cases 75\/78 (남은 것: format-precmd, generate-seed, reg-sort-amount)/; s/`-G\/--gain`, `-A`, `-t\/-T` 식, `--by-payee`/`-A`, `-t\/-T` 식, `--by-payee`/; s/안 한 것: `--gain`, `-A` 와/안 한 것: `-A` 와/; s/`bal\/reg -G`, `--pivot`\(reg\), `print -M`/`print -M`/; s/`-G\/--gain`, `--display amount>5`/`--display amount>5`/; s/sot\/cases reg-sort-amount, reg-gain, cmd-generate-seed/sot\/cases reg-sort-amount, cmd-generate-seed/' $f
perl -0pi -e 's/(\| 로트 가격 매도의 손익 \|)/| `-G\/--gain` (bal, reg) | 옮김 (compare\/full\/balance\/lot-gain) | 시세 환산 − 비용. bal 은 최신 시세, reg 는 게시물 날짜 + 재평가 행 |\n$1/' $f
