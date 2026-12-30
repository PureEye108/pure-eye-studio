PhotoCraft commit 5e297bf107d4768c80c56f8e38445bc7a0a029c7
git clone https://github.com/storytold/photocraft && cd photocraft && git checkout 5e297bf107d4768c80c56f8e38445bc7a0a029c7 && git apply ../pure-eye.patch
cargo build --release -p pure-eye-details   (Windows with mingw: --target x86_64-pc-windows-gnu; about 8 GB memory and 8 GB swap)
