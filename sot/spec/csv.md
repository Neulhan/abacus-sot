---
id: "S-csv"
종류: "스펙"
상태: "확정"
title: "csv"
applies_to: ["csv"]
checks: ["cmd-csv"]
근거:
  - "src/report.h:699-709 — csv_format_ 기본값"
  - "src/report.cc:1180-1221 — quoted(`\"` → `\\\"`), join(개행 → 두 글자 `\\n`)"
  - "./dev build/abacus -f c.dat csv, csv -M, csv --by-payee, csv --dow, csv --format '%(quoted(account))\\n' (compare/full/csv)"
기댄 것: ["facts/zero-hidden.md"]
---

- 줄 하나가 게시물 하나. 머리글 줄은 없다. 열: 날짜(`2024/01/15` 쓴 형식, `--date-format` 이 있으면 그 형식), 코드, 수취인, 계정(가상은 `(…)`/`[…]` 포함), 상품 기호(0 합이 상품 없으면 빈칸), 수량(소수 끝 0 은 뗀 `42.5`, `1000`), 상태(`*` 정산, `!` 보류), 메모. 모든 칸은 큰따옴표로 감싼다.
- 메모 칸은 게시물 메모, 거래 메모 순으로 개행으로 이어 붙이고 개행은 글자 `\n` 으로 바꾼다.
- 0 금액 행은 `--empty` 없이는 안 나온다. `-M`, `--by-payee`, `--dow` 같은 묶음 옵션은 register 와 같게 묶인다 (수취인 칸은 `- 24-Jan-31`, 요일 등).
- `--format`(또는 `--csv-format`)이 있으면 그 형식을 쓴다. 이때 `account` 는 가상 괄호 없는 이름, `display_account` 는 괄호 포함.
