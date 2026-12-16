# ARA 250 — Quadros Colaborativos
.PHONY: build test demo serve grafico assets check clean
build:
	cargo build --release
test:
	cargo test
demo: build
	./bin/ara250 demo
serve: build
	./bin/ara250 serve
grafico: build
	./bin/ara250 grafico assets/grafico.svg
assets:
	python3 tools/make_assets.py
check: test
	cargo build --release
	./bin/ara250 grafico /tmp/grafico-250.svg
	diff assets/grafico.svg /tmp/grafico-250.svg
	./bin/ara250 demo > /dev/null
	./bin/ara250 analisar exemplo/quadro-exemplo.jsonl > /dev/null
clean:
	cargo clean
