.PHONY: dev build lint format test verify update

dev:
	yarn tauri dev

build:
	yarn tauri build

lint:
	yarn tsc
	yarn lint

format:
	yarn format
	cd src-tauri && cargo fmt

test:
	yarn test
	yarn rust:test

verify:
	yarn verify

update:
	yarn upgrade --latest
	@echo "TypeScript must stay on 6.x until vue-tsc supports the TS 7 API (see AGENTS.md)"
	cd src-tauri && cargo update
