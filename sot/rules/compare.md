---
id: "R-compare"
종류: "규칙"
상태: "확정"
title: "같다고 보는 기준과 비교 항목 만드는 법"
applies_to: ["common"]
checks: ["env-abacus-file"]
근거:
  - "compare/run.sh:41 — 모든 항목에 ABACUS=<실행 파일 경로> 를 넣어 돌린다"
  - "compare/run.sh — 항목 폴더 복사본에서 실행하고 stdout·stderr·종료 코드를 cmp"
  - "README.md — 채점은 원본과 같게 동작하는지 보는 비공개 테스트"
  - "sot/cases/regen.sh, sot/cases/specs.txt — 한 줄 `이름|저널|명령` 에서 기대값 재생성"
기댄 것: []
---

# 같다고 보는 기준
- stdout, stderr, 종료 코드가 원본과 **바이트 단위**로 같다.
- 조건: `env -i` + `TZ=UTC` + `HOME`=작업 폴더 + `ABACUS`=<실행 파일>, 10초 제한, 항목 폴더 복사본에서 실행.
- 기준에서 빼는 것은 [decisions/D01-found-noargs.md](../decisions/D01-found-noargs.md), 그리고 확인을 기다리는 [questions/O02-address-output.md](../questions/O02-address-output.md)(주소가 찍히는 줄), O05(시간 로그).

# 환경 변수 ABACUS
- 채점 환경에는 `ABACUS`=실행 파일 경로가 늘 켜져 있다. 그래서 `-f` 도 `--args-only` 도 없는 항목은 실행 파일을 장부로 읽는다.
- 새 비교 항목은 `-f` 를 주거나 `env -u ABACUS` 를 쓴다. 경로가 찍힐 수 있는 오류는 `-f - < a.dat` 로 피한다.

# 비교 항목 만들기
- 새 이상 동작은 글 대신 `sot/cases/specs.txt` 에 한 줄을 더하고 `regen.sh` 로 기대값을 만든다. 스펙은 그 항목 이름만 가리킨다.
- 기대값은 항상 원본이 만든다. 손으로 고치지 않는다.

# 실행법
- `./dev bash compare/run.sh /work/rust/target/release/abacus /work/compare/cases` — compare/cases 전체
- `./dev bash compare/run.sh /work/rust/target/release/abacus /work/sot/cases` — sot/cases 전체
- `./dev bash compare/run.sh /work/build/abacus /work/sot/cases` — 원본 자기 일관성 (모두 PASS 여야 함)
- `./dev bash sot/cases/regen.sh` — specs.txt 에서 기대값 재생성 (원본 필요)
