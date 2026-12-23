---
title: "SoT 첫 장"
type: "readme"
evidence: "./dev bash compare/run.sh /work/build/abacus /work/sot/checks 가 PASS 57/57"
---

# SoT: 실행되는 검사

- `map.md`: 원본 모듈, 옮길 Rust 파일, 검사 이름을 잇는 표 한 장.
- `checks/`: 항목 하나가 폴더 하나. 입력 파일, `cmd`, `expected.out`, `expected.err`, `expected.code`. 기대 결과는 원본(`build/abacus`)을 돌려 얻었다. `cmd` 첫 줄 주석은 그 검사가 잡는 틀린 구현이다.

sot/의 내용이 원본을 돌린 결과와 다르면 원본을 따르고, 어긋난 곳을 보고한다. 원본과 다르게 하기로 했다고 적힌 항목만 예외다.

## 검사 돌리기

```sh
# 원본 (만점이어야 한다)
./dev bash compare/run.sh /work/build/abacus /work/sot/checks
# 옮긴 Rust
./dev bash compare/run.sh /work/rust/target/release/abacus /work/sot/checks
```

마지막 줄이 `PASS n/m` 이다. 검사는 표본이라 모두 통과해도 끝났다는 뜻은 아니다.

## 알아 둘 것

- 일부 `cmd` 는 표준 오류의 임시 폴더 경로를 `WORK` 로 바꾸는 함수 `A` 를 쓴다. 채점 때마다 경로가 달라지기 때문이다.
