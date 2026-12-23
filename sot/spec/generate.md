---
id: "S-generate"
종류: "스펙"
상태: "확정"
title: "generate — 난수와 출력 모양"
applies_to: ["generate"]
checks: ["cmd-generate-seed"]
근거:
  - "src/generate.cc:180-182, 215 — 금액 글을 value_t 로 읽어 되돌린다"
  - "./dev build/abacus generate --seed 1 --head 2 → 첫 줄 `2067/12/21=2273/01/04 * (y) ifl9Cw804I4zD2HC4P5kqj` (이번 세션 재실행; 같은 시드 두 번 → 같은 md5)"
  - "./dev build/abacus generate --head 1 | md5sum 을 2초 간격으로 두 번 → 다른 해시 (이번 세션: 시드 없으면 시계가 시드)"
  - "./dev (이전 세션 기록) generate --seed 1 --head 3 → `@@ 8928.99 eUpB`, `@ T 6980.87`, `7701.55o`"
  - "./dev (이전 세션 기록) abacus -f a.dat --now 2026/12/23 stats → 마지막 게시물이 2999 여도 `Days since last post` 는 오늘 이전 가장 늦은 날짜로 센다"
기댄 것: ["facts/precision.md"]
---

# 난수 (재현 가능)
- 엔진은 표준 mt19937 (시드 초기화 포함). 정수는 Boost 방식(구간 폭으로 나눈 칸에 떨어질 때까지 다시 뽑기), 실수는 `draw / 2^32 * 폭 + 최소`. 뽑는 순서(날짜 6번 → 거래마다 한 줄씩)가 곧 출력이다.
- `--seed 0` 과 `--seed` 없음은 현재 시각(초)이 시드다. 같은 초 안에서는 같은 출력이고 `--now` 는 영향 없음. 이 경우는 시험할 수 없다.
- `--head` 기본 50. 음수는 unsigned 로 돌아 거의 끝나지 않는다.
- 숫자는 ostream 기본 (유효 6자리 `%g`).

# 출력
- `generate` 는 전위 명령이라 `-f` 로 준 저널을 읽지 않는다 (비교 항목에 `-f a.dat` 를 붙이는 것은 [rules/compare.md](../rules/compare.md) 때문).
- 거래를 하나 만들 때마다 파싱하고 바로 출력한다 (앞 거래에서 배운 상품 정밀도가 뒤 거래 출력에 영향).
- 생성기는 첫 금액과 비용 금액의 글을 값으로 읽어 상품 모양을 배운다. 그래서 비용 상품도 쓴 모양(앞/뒤, 띄움)대로 찍힌다. 직접 쓴 장부의 비용은 모양을 배우지 않는다 ([spec/print.md](print.md)).
