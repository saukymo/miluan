use flate2::{Compression, write::ZlibEncoder};
use serde_json::Value;
use std::{env, fs, path::PathBuf};

fn input(name: &str) -> Value {
    let path = format!("data/{name}.json");
    println!("cargo:rerun-if-changed={path}");
    let data = fs::read(&path).unwrap_or_else(|e| panic!("{path}: {e}"));
    serde_json::from_slice(&data).unwrap_or_else(|e| panic!("{path}: {e}"))
}

fn pack(name: &str, data: &Value) {
    let dest = PathBuf::from(env::var_os("OUT_DIR").unwrap()).join(name);
    let mut encoder = ZlibEncoder::new(Vec::new(), Compression::best());
    serde_json::to_writer(&mut encoder, data).unwrap();
    fs::write(dest, encoder.finish().unwrap()).unwrap();
}

fn main() {
    // The selected builds override the copy in the generated reference.
    // Merge once here so normal startup parses one catalog, once.
    let mut catalog = input("catalog");
    let mut builds = input("builds");
    let heroes = catalog["heroes"].as_object_mut().expect("catalog.heroes");
    let picks = builds["picks"].as_object_mut().expect("builds.picks");
    assert!(heroes.keys().eq(picks.keys()), "配装与图鉴的英雄不一致");
    for (key, hero) in heroes {
        hero["picks"] = picks.remove(key).unwrap();
    }
    catalog["hot"] = builds["date"].take();
    catalog.as_object_mut().unwrap().remove("pages");
    pack("catalog.z", &catalog);
    pack("names.z", &input("names"));
    println!("cargo:rerun-if-changed=data/icons");
    #[cfg(windows)]
    {
        println!("cargo:rerun-if-changed=data/miluan.ico");
        println!("cargo:rerun-if-changed=data/miluan.rc");
        embed_resource::compile("data/miluan.rc", embed_resource::NONE)
            .manifest_required()
            .expect("无法嵌入 Windows 应用图标");
    }
}
