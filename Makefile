BIN         := cosmic-ext-peek-switcher
APPLET_BIN  := cosmic-ext-peek-switcher-applet
INSTALL_DIR := $(HOME)/.local/bin
APPS_DIR    := $(HOME)/.local/share/applications
CARGO       := $(HOME)/.cargo/bin/cargo

.PHONY: all build install uninstall enable disable run

all: build

build:
	$(CARGO) build --release

install: build
	@mkdir -p $(INSTALL_DIR) $(APPS_DIR)
	install -Dm755 target/release/$(BIN) $(INSTALL_DIR)/$(BIN)
	install -Dm755 target/release/$(APPLET_BIN) $(INSTALL_DIR)/$(APPLET_BIN)
	sed "s|^Exec=.*|Exec=$(INSTALL_DIR)/$(APPLET_BIN)|" \
		data/dev.cosmicext.PeekSwitcherApplet.desktop > $(APPS_DIR)/dev.cosmicext.PeekSwitcherApplet.desktop
	@$(MAKE) --no-print-directory enable

uninstall:
	@$(MAKE) --no-print-directory disable
	rm -f $(INSTALL_DIR)/$(BIN) $(INSTALL_DIR)/$(APPLET_BIN) $(APPS_DIR)/dev.cosmicext.PeekSwitcherApplet.desktop

enable:
	@bash scripts/enable.sh

disable:
	@bash scripts/disable.sh

# Run in the foreground with logging, without touching shortcuts — for debugging.
run:
	RUST_LOG=debug $(CARGO) run --release --bin $(BIN)
