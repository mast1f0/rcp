.PHONY: install

install:
	cargo build --release
	sudo mv target/release/rcp /usr/local/bin