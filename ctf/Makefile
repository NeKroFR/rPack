RPACK ?= ../target/release/rpack
CHALLENGE := challenge/rpack-challenge

.PHONY: all packer clean distclean inspect antidebug dump disasm flag demo repack analysis

all: $(CHALLENGE)

$(RPACK):
	cd .. && cargo build --release --locked

packer: $(RPACK)

build:
	mkdir -p build challenge

build/checker: src/checker.c | build
	cc -O2 -s -o $@ $<

$(CHALLENGE): build/checker $(RPACK)
	@if [ ! -f $@ ]; then $(RPACK) --anti-vm --quiet build/checker $@; fi

repack: build/checker $(RPACK)
	rm -f $(CHALLENGE)
	$(RPACK) --anti-vm --quiet build/checker $(CHALLENGE)

inspect: $(CHALLENGE)
	python3 solve/01_inspect.py $(CHALLENGE)

antidebug: $(CHALLENGE)
	./solve/02_antidebug.sh

inner.elf: $(CHALLENGE)
	python3 solve/03_dump.py $(CHALLENGE) inner.elf

dump: inner.elf

disasm: inner.elf
	./solve/04_disasm.sh inner.elf

flag:
	python3 solve/05_solve.py

analysis:
	./analysis/run.sh

demo: $(CHALLENGE)
	@python3 solve/01_inspect.py $(CHALLENGE) | sed -n '1,7p'
	@echo 'flag{rP4ck_l4y3rs_4r3_fun}' | ./$(CHALLENGE)
	@python3 solve/03_dump.py $(CHALLENGE) /tmp/rpack-inner.elf
	@echo 'flag{rP4ck_l4y3rs_4r3_fun}' | /tmp/rpack-inner.elf
	@python3 solve/05_solve.py

clean:
	rm -rf build inner.elf

distclean: clean
	rm -f challenge/rpack-challenge
