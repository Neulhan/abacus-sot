---
id: "F-journal-syntax"
종류: "사실"
상태: "확정"
title: "장부 글에서 코드만 봐서는 틀리기 쉬운 것: 메모, 수취인의 `;`, 보조 날짜"
applies_to: ["parser", "print", "register", "payees"]
checks: ["payee-semicolon", "directives-mix", "auxdate-print", "auxdate-register"]
근거:
  - "src/item.cc:78-86 — append_note: `;` 바로 뒤 글자(맨 앞 공백 포함)를 그대로 저장"
  - "src/print.cc:154-177 — print_note 는 `;` 뒤에 그 글자를 그대로 낸다"
  - "./dev (이전 세션 기록) abacus -f a.dat reg --format '%(note)\\n' (`; note` 한 줄) → ` note` (맨 앞 공백이 있다)"
  - "./dev (이전 세션 기록) payees → `Pay ; memo` 를 그대로 냄 (거래 첫 줄 `Pay ; memo`)"
  - "./dev (이전 세션 기록) `Y2023` + `1/2` → `23-Jan-02`; `2024/01/01=2024/01/03` 은 print 가 그대로 찍고 reg --effective 가 날짜를 `24-Jan-03` 으로 바꿈"
기댄 것: []
---

- 메모(거래·게시물 `note`)는 `;` 뒤 글자를 그대로 둔다. 맨 앞 공백도 남고, 여러 줄이면 `\n` 으로 잇는다. 출력할 때도 `;` 뒤에 그대로 낸다.
- 거래 첫 줄 `Pay ; memo` 의 `;` 이하는 코멘트가 아니라 **수취인의 일부**다 (`payees` 가 `Pay ; memo` 를 낸다).
- 지시어 `account`/`alias`/`commodity`/`payee`/`define`/`Y` 를 담은 장부는 오류 없이 읽힌다. `Y` 는 연도 없는 날짜의 연도가 된다.
- 보조 날짜 `날짜=보조` 는 `print` 에서 그대로 찍히고 `reg --effective` 가 보조 날짜를 쓴다.
