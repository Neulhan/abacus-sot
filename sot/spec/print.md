---
id: "S-print"
종류: "스펙"
상태: "확정"
title: "print"
applies_to: ["print"]
checks: ["cmd-print", "cmd-print-raw", "cmd-print-zero-hidden", "usd-suffix", "auxdate-print", "directives-mix"]
근거:
  - "src/print.cc:154-177 — print_note"
  - "src/item.cc:78-86 — append_note"
  - "./dev (이전 세션 기록) abacus -f full.dat print → 입력 `$1,000.00` 이 `$1,000.000` 으로 다시 찍힘; `print --raw` 는 `$42.50` 처럼 입력 그대로"
  - "./dev (이전 세션 기록) abacus -f usd.dat print (`1,000.50 USD` 와 `USD 2.5` 가 섞임) → `1,000.50 USD` / `2.50 USD`"
  - "./dev (이전 세션 기록) abacus -f p1.dat print (`@ 5 BBB`) → `@ BBB5`; (`10 AAA (t) @ 5 BBB`) → `10 AAA {BBB5} [2020/05/05] (t) @ BBB5`"
  - "./dev (이전 세션 기록) abacus -f full.dat print Misc → 출력 없음, 코드 0"
기댄 것: ["facts/precision.md", "facts/zero-hidden.md", "facts/journal-syntax.md"]
---

# 출력
- 거래를 모아 두었다가 **모든 거래를 읽은 뒤** 끝에 찍는다. 그때의 상품 정밀도·모양이 쓰인다. 거래 사이는 빈 줄 하나.
- 게시물 줄: 계정 폭 36(더 긴 이름이 있으면 그 폭), 금액은 폭 12 오른쪽 맞춤, 이름과 금액 사이 최소 두 칸. 금액이 계산된(생략된) 게시물은 이름만.
- 비용 `@` 는 (비용/수량) 절댓값, `@@` 는 비용 절댓값. 비용 글은 읽을 때 상품 모양을 배우지 않는다 (`@ 5 BBB` → `@ BBB5`).
- 금액에 사용자 태그가 있고 비용이 있으면 `{단가} [날짜]` 가 채워진다 (단가 소수 자리 = 수량 정밀도 + 비용 상품 정밀도 + 6). 태그가 없으면 계산된 단가·날짜는 숨는다.
- 메모가 다음 줄에 있었으면 `    ; 메모` 로 다음 줄에. 메모는 `;` 뒤 글자를 그대로 낸다 ([facts/journal-syntax.md](../facts/journal-syntax.md)).
- `--raw` 는 입력 글자 그대로.
- 상품 표기(접미/접두, `,` 구분)는 상품의 속성이라 `USD 2.5` 도 `2.50 USD` 로 찍힌다.
- 0 금액 거래는 `--empty` 없이는 안 찍힌다 ([facts/zero-hidden.md](../facts/zero-hidden.md)).
