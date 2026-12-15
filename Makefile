# ARA 827 — Coreografia
.PHONY: build test demo sequencia formacao serve grafico assets check clean

build:
	cargo build --release

test:
	cargo test

demo: build
	./bin/ara827 demo

sequencia: build
	./bin/ara827 sequencia --folha

formacao: build
	./bin/ara827 formacao --tipo circulo --bailarinos 8

serve: build
	./bin/ara827 serve

grafico: build
	./bin/ara827 grafico assets/grafico.svg

assets:
	python3 tools/make_assets.py

check: test grafico
	./bin/ara827 grafico /tmp/grafico-827.svg
	diff assets/grafico.svg /tmp/grafico-827.svg

clean:
	cargo clean
