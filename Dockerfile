FROM asciidoctor/docker-asciidoctor

# Ärjy brand fonts (all SIL Open Font License), checksum-verified.
#   Headings:  Barlow Condensed      Display/cover: Saira Stencil One
#   Body text: Inter                 Technical/telemetry: JetBrains Mono
ARG INTER_VERSION=4.1
ARG INTER_SHA256=9883fdd4a49d4fb66bd8177ba6625ef9a64aa45899767dde3d36aa425756b11e
ARG JETBRAINS_MONO_VERSION=2.304
ARG JETBRAINS_MONO_SHA256=6f6376c6ed2960ea8a963cd7387ec9d76e3f629125bc33d1fdcd7eb7012f7bbf
ARG GOOGLE_FONTS_COMMIT=1179807583d55291a13604e30b6affd988d08bb4

RUN set -eu; \
    dir=/usr/share/fonts/arjy; mkdir -p "$dir"; cd /tmp; \
    get() { wget -q -O "$2" "$1"; echo "$3  $2" | sha256sum -c -; }; \
    get "https://github.com/rsms/inter/releases/download/v${INTER_VERSION}/Inter-${INTER_VERSION}.zip" inter.zip "$INTER_SHA256"; \
    unzip -q inter.zip -d inter; \
    for face in Regular Bold Italic BoldItalic; do cp "inter/extras/ttf/Inter-$face.ttf" "$dir/"; done; \
    cp inter/LICENSE.txt "$dir/Inter-LICENSE.txt"; \
    get "https://github.com/JetBrains/JetBrainsMono/releases/download/v${JETBRAINS_MONO_VERSION}/JetBrainsMono-${JETBRAINS_MONO_VERSION}.zip" jbm.zip "$JETBRAINS_MONO_SHA256"; \
    unzip -q jbm.zip -d jbm; \
    for face in Regular Bold Italic BoldItalic; do cp "jbm/fonts/ttf/JetBrainsMono-$face.ttf" "$dir/"; done; \
    cp jbm/OFL.txt "$dir/JetBrainsMono-OFL.txt"; \
    gf="https://raw.githubusercontent.com/google/fonts/${GOOGLE_FONTS_COMMIT}/ofl"; \
    get "$gf/barlowcondensed/BarlowCondensed-Regular.ttf" "$dir/BarlowCondensed-Regular.ttf" 583cec5da3b84bc4dc7c9c72e2a565c94d34e431518b19d7e250b7830ad5f996; \
    get "$gf/barlowcondensed/BarlowCondensed-SemiBold.ttf" "$dir/BarlowCondensed-SemiBold.ttf" 7b619d14bc2327509a9ef32b0890f709626f7ecc9ff61191c2a4314c5499d2d9; \
    get "$gf/barlowcondensed/BarlowCondensed-Bold.ttf" "$dir/BarlowCondensed-Bold.ttf" e476562ec9c1e16cf16475895b511f08c804f438cc9a9f80a44ea50a0eeb5b65; \
    get "$gf/barlowcondensed/BarlowCondensed-BoldItalic.ttf" "$dir/BarlowCondensed-BoldItalic.ttf" d8694f65cd70c3e5e600ead37657aab0adb5f63b275d0c1f6f4a7046de222145; \
    get "$gf/barlowcondensed/OFL.txt" "$dir/BarlowCondensed-OFL.txt" 186d750eb496a4c17a76385f82be6aea2ac1cf2de074a811d63786cf374ea73f; \
    get "$gf/sairastencilone/SairaStencilOne-Regular.ttf" "$dir/SairaStencilOne-Regular.ttf" 781496fdaf8e04cf6741b31025f6b4ba84f66021b097a8e0d85cbea2180cf223; \
    get "$gf/sairastencilone/OFL.txt" "$dir/SairaStencilOne-OFL.txt" fc7c16a0d286a351a7de245a0bd661275e9d393de8955c7fa37ef3c8b85b7e3e; \
    rm -rf /tmp/inter /tmp/inter.zip /tmp/jbm /tmp/jbm.zip

WORKDIR /documents
