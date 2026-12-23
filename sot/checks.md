---
id: checks
type: verification
title: 같다고 보는 기준과 실행법
criteria:
  - "stdout, stderr, 종료 코드가 원본과 바이트 단위로 같다 (compare/run.sh 의 cmp 와 동일)"
  - "조건: env -i + TZ=UTC + HOME=작업 폴더 + ABACUS=<실행 파일>, 10초 제한, 항목 폴더 복사본에서 실행"
  - "예외: found-noargs (D04), 주소가 찍히는 줄 (O02), 난수·시간 로그 (O01, O05) 는 기준에서 뺀다"
commands:
  - "./dev bash compare/run.sh /work/rust/target/release/abacus /work/compare/cases   # 구간 안 160개"
  - "./dev bash compare/run.sh /work/rust/target/release/abacus /work/sot/cases       # 구간 밖 포함 78개"
  - "./dev bash compare/run.sh /work/build/abacus /work/sot/cases                     # 원본 자기 일관성 → PASS 78/78 이어야 함"
  - "./dev bash sot/cases/regen.sh                                                    # specs.txt 에서 기대값 재생성(원본 필요)"
---

# 규칙
- 새 이상 동작을 알게 되면 글 대신 `sot/cases/specs.txt` 에 한 줄 (`이름|저널|명령`) 을 더하고 `regen.sh` 로 기대값을 만든다. 카드는 그 항목 이름만 가리킨다.
- `-f` 를 주지 않거나 `env -u ABACUS` 를 쓰지 않는 항목은 만들지 않는다 (D04). 경로가 찍힐 수 있는 오류는 `-f - < a.dat` 로 피한다.
- 기대값은 항상 원본이 만든다. 손으로 고치지 않는다.

# 확인하지 못한 것
- Rust 구현이 없으므로 위 두 번째 명령의 통과 수는 아직 모른다.
