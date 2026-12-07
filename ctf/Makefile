RPACK ?= ../target/release/rpack
CHALLENGE := challenge/rpack-challenge

.PHONY: all packer clean distclean dump demo repack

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

dump: $(CHALLENGE)
	python3 solve/dump.py $(CHALLENGE) inner.elf

demo: $(CHALLENGE)
	@python3 solve/solve_flag.py
	@echo 'flag{rP4ck_l4y3rs_4r3_fun}' | ./$(CHALLENGE)
	@python3 solve/dump.py $(CHALLENGE) /tmp/rpack-inner.elf
	@echo 'flag{rP4ck_l4y3rs_4r3_fun}' | /tmp/rpack-inner.elf

clean:
	rm -rf build inner.elf

distclean: clean
	rm -f challenge/rpack-challenge
