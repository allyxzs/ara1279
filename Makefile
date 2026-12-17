.PHONY: build test demo serve grafico assets check clean
build:
	cargo build --release
test:
	cargo test
demo: build
	./bin/ara1279 demo
serve: build
	./bin/ara1279 serve
grafico: build
	./bin/ara1279 grafico assets/grafico.svg
assets:
	python3 tools/make_assets.py
check: test
	cargo build --release
	./bin/ara1279 grafico /tmp/ara1279-grafico-check.svg
	diff assets/grafico.svg /tmp/ara1279-grafico-check.svg
	./bin/ara1279 demo > /dev/null
	./bin/ara1279 simulate exemplo/treinamento.json > /dev/null
clean:
	cargo clean
