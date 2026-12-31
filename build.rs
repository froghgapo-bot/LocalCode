use std::{env, fs, path::Path};

fn to_pascal(s: &str) -> String {
    s.split('_')
        .map(|w| {
            let mut c = w.chars();
            match c.next() {
                Some(f) => f.to_uppercase().collect::<String>() + c.as_str(),
                None => String::new(),
            }
        })
        .collect()
}

fn main() {
    let out = env::var("OUT_DIR").unwrap();
    let dir = Path::new("src/tools");
    println!("cargo:rerun-if-changed=src/tools");

    let mut files: Vec<String> = fs::read_dir(dir)
        .unwrap()
        .filter_map(|e| e.ok())
        .map(|e| e.path())
        .filter(|p| {
            p.extension().map(|x| x == "rs").unwrap_or(false)
                && p.file_name().unwrap() != "mod.rs"
        })
        .map(|p| p.file_stem().unwrap().to_string_lossy().into_owned())
        .collect();
    files.sort();

    for f in &files {
        println!("cargo:rerun-if-changed=src/tools/{}.rs", f);
    }

    let manifest = env::var("CARGO_MANIFEST_DIR").unwrap();
    let mut code = String::new();
    for f in &files {
        let path = format!("{}/src/tools/{}.rs", manifest, f).replace('\\', "/");
        code.push_str(&format!("#[path = \"{}\"]\nmod {};\n", path, f));
    }
    code.push_str("impl ToolRegistry {\n    fn register_all(&mut self) {\n");
    for f in &files {
        code.push_str(&format!("        self.register({}::{});\n", f, to_pascal(f)));
    }
    code.push_str("    }\n}\n");

    fs::write(Path::new(&out).join("tools_generated.rs"), code).unwrap();
}
