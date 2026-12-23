.PHONY: dev dev-lan check build build-pages e2e new-topic fmt test lint arch-check setup-hooks mutants coverage

setup-hooks:
	git config core.hooksPath .githooks
	chmod +x .githooks/pre-commit .githooks/pre-push scripts/arch_check.sh scripts/check_bundle_size.sh scripts/new_topic.sh

dev:
	trunk serve --open

dev-lan:
	@echo "LAN URL: http://$$(ipconfig getifaddr en0 2>/dev/null || echo 'YOUR-LOCAL-IP'):8080"
	trunk serve --address 0.0.0.0 --port 8080

fmt:
	cargo fmt --all

test:
	cargo test --workspace

lint:
	cargo clippy --workspace --all-targets -- -D warnings
	cargo clippy -p viz-app --target wasm32-unknown-unknown -- -D warnings

arch-check:
	./scripts/arch_check.sh

check:
	cargo fmt --all -- --check
	cargo test --workspace
	cargo clippy --workspace --all-targets -- -D warnings
	cargo clippy -p viz-app --target wasm32-unknown-unknown -- -D warnings
	./scripts/arch_check.sh

build:
	trunk build --release

build-pages:
	VIZ_BASE_PATH=/viz-learner trunk build --release --public-url /viz-learner/
	cp dist/index.html dist/404.html
	touch dist/.nojekyll
	./scripts/check_bundle_size.sh

e2e:
	npm --prefix e2e test

new-topic:
	./scripts/new_topic.sh $(slug)

mutants:
	cargo mutants -p viz-core --timeout 60

coverage:
	cargo llvm-cov -p viz-core --fail-under-lines 85 --ignore-filename-regex 'docs/part[1-4]'
