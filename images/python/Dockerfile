# Runner-Image für Python-Abgaben des Code-Prüfers.
# Der Container wird von der App mit Netzwerk aus, read-only Root-FS und
# tmpfs unter /work und /tmp gestartet.
# Basis-Image per Digest (Manifest-Liste, multi-arch) gepinnt; der Tag dient
# nur der Lesbarkeit; voll qualifiziert, weil Podman keine Kurznamen
# auflöst (ohne unqualified-search-registries). Aktualisierung: Dependabot (docker) bzw.
# `skopeo inspect --raw docker://docker.io/library/python:<tag> | sha256sum`.
FROM docker.io/library/python:3.15.3-slim-bookworm@sha256:703fe652e2a2e47adbeaad9e7513221004a80f013c7c2e01a5ddccf2854c43cc

ENV LANG=C.UTF-8 \
    LC_ALL=C.UTF-8 \
    PYTHONUNBUFFERED=1 \
    PYTHONIOENCODING=utf-8

RUN groupadd --gid 1000 runner \
 && useradd --uid 1000 --gid 1000 --no-create-home --home-dir /tmp --shell /usr/sbin/nologin runner \
 && mkdir -p /work && chown 1000:1000 /work

USER 1000:1000
WORKDIR /work
CMD ["sleep", "infinity"]
