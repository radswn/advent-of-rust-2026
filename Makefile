.DEFAULT_GOAL := 01

RUSTC ?= rustc
RUSTFMT ?= rustfmt

days := 01 02 03 04 05 06 07 08 09 10 11 12
selected_days := $(filter $(days),$(MAKECMDGOALS))
run_days := $(or $(selected_days),01)
input_mode := $(if $(filter test,$(MAKECMDGOALS)),test,input)
part := $(if $(filter part2,$(MAKECMDGOALS)),2,1)

ifneq ($(filter test,$(MAKECMDGOALS)),)
ifneq ($(filter input,$(MAKECMDGOALS)),)
$(error Choose either test or input for each run)
endif
endif

ifneq ($(filter part1,$(MAKECMDGOALS)),)
ifneq ($(filter part2,$(MAKECMDGOALS)),)
$(error Choose either part1 or part2 for each run)
endif
endif

.PHONY: $(days) test input part1 part2 fmt

$(days): %: %/$(input_mode).txt %/main.rs
	@set -eu; \
	  run_dir=$$(mktemp -d); \
	  trap 'rm -f -- "$$run_dir/$@/input.txt" "$$run_dir/day$@"; rmdir -- "$$run_dir/$@" "$$run_dir"' EXIT; \
	  mkdir "$$run_dir/$@"; \
	  ln -s "$(CURDIR)/$<" "$$run_dir/$@/input.txt"; \
	  $(RUSTC) --edition=2024 --crate-name day$@ "$@/main.rs" -o "$$run_dir/day$@"; \
	  cd "$$run_dir"; \
	  ./day$@ $(part)

test input part1 part2: $(run_days) ; @:

fmt:
	find . -path './.git' -prune -o -type f -name '*.rs' -exec $(RUSTFMT) --edition 2024 {} +
