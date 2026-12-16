# Source from the checkout root. An Xcode update can leave the compiler unmounted.
export PATH="$HOME/.cargo/bin:$HOME/.bun-1.4.5/bin:$PATH"
if [ "$(uname -s)" = Darwin ] && [ -z "${EXACT_METAL_TOOLCHAIN:-}" ] && ! xcrun --sdk macosx metal --version >/dev/null 2>&1; then
    for tool in /var/run/com.apple.security.cryptexd/mnt/com.apple.MobileAsset.MetalToolchain-*/Metal.xctoolchain/usr/bin "$PWD"/../../scratch/rainharp-lab/metal/Metal.xctoolchain/usr/bin; do
        if [ -x "$tool/metal" ] && [ -x "$tool/metallib" ]; then
            export EXACT_METAL_TOOLCHAIN="$tool"
            EXACT_METAL_SDK_MACOSX=$(xcrun --sdk macosx --show-sdk-path)
            export EXACT_METAL_SDK_MACOSX
            break
        fi
    done
fi
