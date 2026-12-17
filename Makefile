.PHONY: build test demo grafico serve assets check clean

build:
	cargo build --release

test:
	cargo test

demo:
	./bin/ara1031 demo

grafico:
	./bin/ara1031 grafico assets/grafico.svg

serve:
	./bin/ara1031 serve

assets:
	python3 tools/make_assets.py

check: test
	./bin/ara1031 grafico /tmp/grafico-1031.svg
	diff assets/grafico.svg /tmp/grafico-1031.svg
	./bin/ara1031 demo > /dev/null
	./bin/ara1031 orientar exemplo/local-exemplo.json > /dev/null

clean:
	cargo clean
