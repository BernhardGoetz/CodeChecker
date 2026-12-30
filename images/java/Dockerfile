# Runner-Image für Java-Abgaben des Code-Prüfers.
# Der Container wird von der App mit Netzwerk aus, read-only Root-FS und
# tmpfs unter /work und /tmp gestartet.
# Basis-Image per Digest (Manifest-Liste, multi-arch) gepinnt; der Tag dient
# nur der Lesbarkeit; voll qualifiziert, weil Podman keine Kurznamen
# auflöst (ohne unqualified-search-registries). Aktualisierung: Dependabot (docker) bzw.
# `skopeo inspect --raw docker://docker.io/library/eclipse-temurin:<tag> | sha256sum`.
FROM docker.io/library/eclipse-temurin:26.0.2.1_1-jdk-noble@sha256:9c0e8eddecccc0d5679b317b0c90fa7103ad25cae33df1c00280675eb681c7f8

ENV LANG=C.UTF-8 \
    LC_ALL=C.UTF-8

# Das Ubuntu-Basisimage bringt bereits einen Benutzer mit UID 1000 mit
# ("ubuntu"); er wird durch einen unprivilegierten "runner" ersetzt.
RUN userdel --remove ubuntu 2>/dev/null || true \
 && groupadd --gid 1000 runner \
 && useradd --uid 1000 --gid 1000 --no-create-home --home-dir /tmp --shell /usr/sbin/nologin runner \
 && mkdir -p /work && chown 1000:1000 /work

USER 1000:1000
WORKDIR /work
CMD ["sleep", "infinity"]
