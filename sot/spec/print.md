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

# 추가로 확인한 것
- `print --generated`(와 equity)는 계산된 `{단가} [날짜]` 표기를 보인다 ([facts/exchange-price-rounding.md](../facts/exchange-price-rounding.md)).
- `=` 뒤의 잔액 단언(`$1,000.00 = $1,000.00`)은 `print` 가 `= 금액` 으로 그대로 다시 쓴다.
- `--only 식` 은 게시물 단위 필터이고 하나라도 통과하면 그 거래 전체가 나온다.
- `print --raw` 는 거래가 있던 줄들을 파일에서 다시 읽어 낸다. 마지막 개행은 지우고 `\n` 하나를 붙인다.
- `-M/-W/-D/--subtotal` 은 합성 거래가 게시물을 갖지 않아 `날짜 - 끝날짜` 머리글 한 줄만 나온다 (끝날짜는 `%y-%b-%d`, `--date-format` 이 있으면 둘 다 그 모양). `--pivot` 도 게시물마다 머리글만. `-V` 는 시세가 바뀐 날 `날짜 Commodities revalued` 머리글만 끼어든다 (register 의 재평가 행과 같은 자리).
- 아직 안 한 것: `--anon`(원본이 주소·난수를 해시에 섞어 실행마다 다름), `--collapse/--depth`, `--sort-xacts`.
