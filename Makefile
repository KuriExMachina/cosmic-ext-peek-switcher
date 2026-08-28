BIN         := cosmic-ext-peek-switcher
INSTALL_DIR := $(HOME)/.local/bin
CARGO       := $(HOME)/.cargo/bin/cargo

.PHONY: all build install uninstall enable disable run

all: build

build:
	$(CARGO) build --release

install: build
	@mkdir -p $(INSTALL_DIR)
	install -Dm755 target/release/$(BIN) $(INSTALL_DIR)/$(BIN)
	@$(MAKE) --no-print-directory enable

uninstall:
	@$(MAKE) --no-print-directory disable
	rm -f $(INSTALL_DIR)/$(BIN)

enable:
	@bash scripts/enable.sh

disable:
	@bash scripts/disable.sh

# Run in the foreground with logging, without touching shortcuts — for debugging.
run:
	RUST_LOG=debug $(CARGO) run --release
