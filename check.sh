#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
work=$(mktemp -d)
trap 'rm -rf -- "$work"' EXIT
g++ -std=c++20 -O2 C++/main.cpp -o "$work/cpp"
cargo build -q --release --manifest-path Rust/Cargo.toml --target-dir "$work/target"
check() {
  local answer
  answer=$("$1" --file "$db" --query "$2")
  [[ "$answer" == "$3" ]] || { echo "$2 gave $answer, expected $3" >&2;exit 1; }
  printf '%s > %s => %s\n' "$(basename "$1")" "$2" "$answer"
}
for lang in cpp rust; do
  db="$work/$lang.db"
  a="$work/cpp"
  b="$work/target/release/lab1"
  if [[ "$lang" == rust ]]; then temp="$a";a="$b";b="$temp";fi
  check "$a" "MCREATE a" OK
  check "$b" "MPUSH a 8" 8
  check "$a" "MINSERT a 0 5" 5
  check "$b" "MSET a 1 9" 9
  check "$a" "PRINT a" "[5 9]"
  check "$b" "MLEN a" 2
  check "$a" "MGET a 0" 5
  check "$b" "MDEL a 0" 5
  for p in F L;do
    check "$a" "${p}PUSH $p 2" 2
    check "$b" "${p}PUSHBEFORE $p 2 1" 1
    check "$a" "${p}PUSHAFTER $p 2 3" 3
    check "$b" "${p}PUSHHEAD $p 0" 0
    check "$a" "${p}PUSHTAIL $p 4" 4
    check "$b" "${p}FIND $p 4" 4
    check "$a" "${p}GET $p 2" 2
    check "$b" "${p}REVERSE $p" "[4 3 2 1 0]"
    check "$a" "${p}DELBEFORE $p 2" 1
    check "$b" "${p}DELAFTER $p 2" 3
    check "$a" "${p}DELHEAD $p" 0
    check "$b" "${p}DELTAIL $p" 4
    check "$a" "${p}DEL $p 2" 2
    check "$b" "${p}FIND $p 9" -1
  done
  for p in S Q;do
    first=a
    if [[ "$p" == S ]];then first=b;fi
    check "$a" "${p}PUSH $p a" a
    check "$b" "${p}PUSH $p b" b
    check "$a" "${p}GET $p" "$first"
    check "$b" "${p}POP $p" "$first"
  done
  for x in 8 4 1 6 2 5;do check "$a" "TINSERT t $x" "$x";done
  check "$b" "ISMEMBER t 2" TRUE
  check "$b" "TGET t 9" FALSE
  check "$a" "TCOMPLETE t" TRUE
  check "$b" "PRINT t" "[8 4 1 6 2 5]"
  cp "$db" "$work/before"
  for exe in "$a" "$b";do
    for cmd in "MGET a 99" "QPOP a" "FDELHEAD F" "TDEL t 2";do
      if "$exe" --file "$db" --query "$cmd" 2>/dev/null;then exit 1;fi
      cmp "$db" "$work/before"
    done
  done
done
echo "OK: both journal directions and rejected commands"
