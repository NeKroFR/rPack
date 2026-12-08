#!/usr/bin/env bash
# Regenerate every captured artifact from the committed challenge.
set -euo pipefail
cd "$(dirname "$0")/.."

sha256sum -c analysis/expected.sha256
rm -rf analysis/raw
mkdir -p analysis/raw

{
  echo '$ file challenge/rpack-challenge'
  file challenge/rpack-challenge
  echo
  echo '$ readelf -h challenge/rpack-challenge'
  readelf -h challenge/rpack-challenge
  echo
  echo '$ readelf -l challenge/rpack-challenge'
  readelf -l challenge/rpack-challenge
} > analysis/00_elf.txt

{
  echo '$ xxd -s -256 challenge/rpack-challenge'
  xxd -s -256 challenge/rpack-challenge
} > analysis/01_trailer_hex.txt

python3 solve/01_inspect.py challenge/rpack-challenge --extract analysis/raw > analysis/01_inspect.txt

{
  echo '$ file analysis/raw/*.bin'
  file analysis/raw/*.bin
  echo
  echo '$ xxd -l 32 analysis/raw/encrypted.bin'
  xxd -l 32 analysis/raw/encrypted.bin
  echo
  echo '$ xxd -l 32 analysis/raw/a1.bin'
  xxd -l 32 analysis/raw/a1.bin
  echo
  echo '$ sha256sum analysis/raw/*.bin'
  sha256sum analysis/raw/*.bin
} > analysis/02_extract.txt

{
  echo '$ strings challenge/rpack-challenge | grep -i "flag{"'
  strings challenge/rpack-challenge | grep -i 'flag{' || echo 'no plaintext flag'
  echo
  echo '$ strings analysis/raw/encrypted.bin | grep -i "flag{"'
  strings analysis/raw/encrypted.bin | grep -i 'flag{' || echo 'no plaintext flag'
} > analysis/03_strings.txt

./solve/02_antidebug.sh > analysis/04_antidebug.txt 2>&1
python3 solve/03_dump.py challenge/rpack-challenge analysis/raw/inner.elf > analysis/05_dump.txt 2>&1
./solve/04_disasm.sh analysis/raw/inner.elf > analysis/06_disasm.txt 2>&1

{
  echo '$ file analysis/raw/inner.elf'
  file analysis/raw/inner.elf
  echo
  echo '$ readelf -h analysis/raw/inner.elf'
  readelf -h analysis/raw/inner.elf
} > analysis/07_inner_elf.txt

{
  python3 solve/05_solve.py
  echo
  echo "$ echo 'flag{rP4ck_l4y3rs_4r3_fun}' | ./challenge/rpack-challenge"
  echo 'flag{rP4ck_l4y3rs_4r3_fun}' | ./challenge/rpack-challenge
} > analysis/08_flag.txt

echo "analysis artifacts regenerated"
