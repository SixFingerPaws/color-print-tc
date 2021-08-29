.PHONY: readme test

before-publish: test readme doc
	@ git status

test:
	@ cargo test
	@ cargo test --features terminfo

doc:
	@ cargo doc
	@ cargo doc --features terminfo

docpriv:
	@ cargo doc --document-private-items
	@ cargo doc --features terminfo --document-private-items

readme: README.md color-print/README.md

README.md: color-print/src/lib.rs
	@ cd color-print; cargo readme > ../README.md
	@ sed -i 's/\[\(`[^`]*`\)]/\1/g' README.md

color-print/README.md: README.md
	@ cp README.md color-print
