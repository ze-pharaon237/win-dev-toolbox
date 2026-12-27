# F-06, RG-25 : tout passe par Docker. Rien d'autre que Docker et make n'est nécessaire.
IMAGE := ngblays-devtoolbox-dev

# Le conteneur est jetable, ne voit que ce dossier et travaille avec mon compte.
# --init et TINI_KILL_PROCESS_GROUP : Ctrl+C arrête aussi cargo, pas seulement le client Docker.
RUN := docker run --rm --init -e TINI_KILL_PROCESS_GROUP=1 --user $(shell id -u):$(shell id -g) -v "$(CURDIR)":/app $(IMAGE)

.PHONY: help image check check-ci build fmt lock clean

help:
	@echo "make check  formatage, lint, tests et dépendances"
	@echo "make check-ci  comme check, sans les tests d'interface et de confidentialité"
	@echo "make build  exe Windows dans dist/"
	@echo "make fmt    remet le code en forme"
	@echo "make lock   met Cargo.lock à jour après un changement de version"
	@echo "make clean  supprime target/ et dist/"

# Le Dockerfile est lu seul : aucun fichier du projet n'est envoyé à Docker.
image:
	docker build --quiet --tag $(IMAGE) - < Dockerfile

check: image
	$(RUN) sh scripts/check.sh

# ADR 0001 : la CI ne lance que les tests unitaires.
check-ci: image
	$(RUN) sh scripts/check.sh ci

build: image
	$(RUN) sh scripts/build.sh

fmt: image
	$(RUN) cargo fmt --all

# Ne change que les versions du projet, pas celles des bibliothèques (RG-24).
lock: image
	$(RUN) cargo update --workspace

clean:
	rm -rf target dist
