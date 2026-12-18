.PHONY: build test demo serve grafico assets check clean
build:
	cargo build --release
test:
	cargo test
demo: build
	./bin/ara1423 demo
serve: build
	./bin/ara1423 serve
grafico: build
	./bin/ara1423 grafico assets/grafico.svg
assets:
	python3 tools/make_assets.py
check: test
	cargo build --release
	./bin/ara1423 grafico /tmp/ara1423-grafico-check.svg
	diff assets/grafico.svg /tmp/ara1423-grafico-check.svg
	./bin/ara1423 demo > /dev/null
	./bin/ara1423 transfer exemplo/transfer.json > /dev/null
clean:
	cargo clean
