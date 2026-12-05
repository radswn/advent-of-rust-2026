input_mode := $(if $(filter test,$(MAKECMDGOALS)),test,input)
part := $(if $(filter part2,$(MAKECMDGOALS)),2,1)

ifneq ($(filter test,$(MAKECMDGOALS)),)
ifneq ($(filter input,$(MAKECMDGOALS)),)
$(error Choose either test or input for each run)
endif
endif

.PHONY: 01 test input part2

01: 01/$(input_mode).txt
	@set -eu; \
	  run_dir=$$(mktemp -d); \
	  trap 'rm -f -- "$$run_dir/01/input.txt"; rmdir -- "$$run_dir/01" "$$run_dir"' EXIT; \
	  mkdir "$$run_dir/01"; \
	  ln -s "$(CURDIR)/$<" "$$run_dir/01/input.txt"; \
	  cd "$$run_dir"; \
	  cargo run --quiet --manifest-path "$(CURDIR)/Cargo.toml" --bin day01 -- $(part)

test input part2: 01 ; @:
