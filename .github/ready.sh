# Makes one of GitHub's machines ready to build and test. test.sh and libraries.sh read it in.
# Compiled libraries fit only where Cargo's own folder has the same path. This is the one on our threads' machines, so that
# they can use the same archive.
export CARGO_HOME=/root/.cargo
sudo mkdir -p "$CARGO_HOME"
sudo chown "$USER" "$CARGO_HOME"
sudo chmod a+x /root
packages=(libasound2-dev)
# Mesa draws without a graphics card. Its pictures are compared on this kind of machine only, and no document changes them.
[[ $MACHINE != linux || ${CHECKS:-full} == fast ]] || packages+=(mesa-vulkan-drivers)
sudo apt-get update -q
sudo apt-get install -yq "${packages[@]}"
