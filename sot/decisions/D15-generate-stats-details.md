---
id: D15
type: decision
status: confirmed
title: generate 난수는 mt19937 + Boost 분포로 재현되고, stats 는 --now 에 따라 달라진다
applies_to: [generate, stats]
evidence:
  - "./dev build/abacus generate --seed 1 --head 2 → 첫 거래 헤더 `2067/12/21=2273/01/04 * (y) ifl9Cw804I4zD2HC4P5kqj` 가 Rust 의 mt19937 + 구간 나눔 정수 분포 + [0,1) 실수 분포 구현과 글자 단위로 같다 (generate.rs 단위 시험)"
  - "./dev build/abacus generate (seed 없음) → 초 단위 실제 시계가 시드. 같은 초 안에서는 같은 출력, --now 는 영향 없음"
  - "./dev build/abacus -f a.dat --now 2026/12/23 stats → 마지막 게시물이 미래(2999)여도 `Days since last post` 는 오늘 이전 가장 늦은 날짜로 센다"
checks: [cmd-generate-seed]
---

# 결정 (O01 에 답함)
- 난수는 재현할 수 있다. 엔진은 표준 mt19937(시드 초기화 포함), 정수는 Boost 방식(구간 폭으로 나눈 칸에 떨어질 때까지 다시 뽑기), 실수는 `draw / 2^32 * 폭 + 최소` 이다. 뽑는 순서(날짜 6번 → 거래마다 한 줄씩)가 곧 출력이다.
- 숫자는 ostream 기본(유효 6자리 `%g`)으로 찍힌다. `stats` 의 하루당 게시물 수는 유효 2자리 `%g` (`2.2e-05`).
- `--seed 0` 과 `--seed` 없음은 현재 시각(초)이 시드라 시험할 수 없다. `--head` 기본 50, 음수는 unsigned 로 돌아 거의 끝나지 않는다.
- 거래는 하나 만들 때마다 파싱하고 바로 출력한다 (앞 거래에서 배운 상품 정밀도가 뒤 거래 출력에 영향).
- `generate` 는 전위 명령이라 `-f` 로 준 저널을 읽지 않는다. 비교 항목에 `-f a.dat` 를 붙이는 것은 D04 때문이다.
- `stats` 의 파일 목록은 게시물의 원본 파일 경로(비어 있지 않은 것, 정렬). 비교 항목은 절대 경로가 달라지므로 `sed` 로 앞을 자른다.
