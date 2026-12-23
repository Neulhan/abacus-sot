---
id: "F-exchange-price-rounding"
종류: "사실"
상태: "확정"
title: "계산된 단가는 (수량 정밀도 + 비용 상품 정밀도 + 6) 자리로 반올림된 값이 시세로 기록된다"
applies_to: ["balance", "register", "csv", "print", "equity"]
checks: ["csv/market", "print/generated", "equity/lots"]
근거:
  - "src/pool.cc:428-437 — 나눗셈으로 얻은 단가(keep_precision)는 amount.precision() + 비용 상품 precision + extend_by_digits 로 in_place_roundto"
  - "src/xact.cc:422 — 총액을 쓰지 않고 거래가 균형으로 정해진 비용은 (y / x).abs().unrounded()"
  - "./dev build/abacus -f c.dat csv -V (`Assets:Euro 10.5 EUR` 와 `Assets:Bank $-12`) → 수량 `12.0000000015` (= 1.142857143 × 10.5), 반올림 안 한 값이면 `12`"
  - "./dev build/abacus -f c.dat print --generated → `10.5 EUR {$1.142857143} [2024/01/05]` (소수 9자리 = 1 + 2 + 6)"
기댄 것: ["facts/precision.md"]
---

- 한 줄에 두 상품이 있고 비용을 쓰지 않은 거래(`A 10.5 EUR` / `B $-12`)에서 단가는 12 / 10.5 가 아니라 소수 9자리로 반올림한 `$1.142857143` 이다.
- 그 값이 시세(`-V`, `-X`)와 `{단가}` 표기에 쓰인다. 그래서 -V 는 `$12.0000000015` 처럼 끝이 지저분하게 나온다.
- 사용자가 `@ $1.25` 처럼 단가를 적었거나 `@@` 총액을 쓴 경우는 keep_precision 이 아니므로 반올림하지 않는다.
