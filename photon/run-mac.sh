cargo build --release
echo "---------------------" >> run.log
../target/release/photon --scene ../sample-scene.zip --png --samples 10 --width 1280 --height 720 --accelerator bvh --bvh-build-method sah4 --threads 1 2> >(tee -a run.log >&2) | open -f -a Preview.app
