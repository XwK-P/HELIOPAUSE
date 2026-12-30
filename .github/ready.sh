# Makes one of GitHub's machines ready to build and test. test.sh and libraries.sh read it in.
# Compiled libraries fit only where Cargo's own folder has the same path.
if [[ $RUNNER_OS == Linux ]]; then
  # This is the one on our threads' machines, so that they can use the same archive.
  export CARGO_HOME=/root/.cargo
  sudo mkdir -p "$CARGO_HOME"
  sudo chown "$USER" "$CARGO_HOME"
  sudo chmod a+x /root
  packages=(libasound2-dev)
  # Mesa draws without a graphics card. Its pictures are compared on this kind of machine only, and no document changes them.
  [[ $MACHINE != linux || ${CHECKS:-full} == fast ]] || packages+=(mesa-vulkan-drivers)
  sudo apt-get update -q
  sudo apt-get install -yq "${packages[@]}"
  # The scripts beside the documents need these. Ubuntu's own are two years older than those that they were written with.
  python3 -m pip install --quiet --user --break-system-packages --only-binary :all: --require-hashes -r .github/python.txt
else
  # Macs and Windows machines have everything already. No thread works on one, so Cargo keeps its usual folder.
  export CARGO_HOME="${CARGO_HOME:-$HOME/.cargo}"
fi
# One of GitHub's machines came with half of our toolchain, and rustup can't complete that (2026-12-30). So it goes first.
rustup toolchain install --no-self-update || {
  rustup toolchain uninstall "$(sed -nE 's/^channel = "(.*)"$/\1/p' rust-toolchain.toml)"
  rustup toolchain install --no-self-update
}
