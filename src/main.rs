//! Local research reports. Output files are created exclusively, never overwritten.
use emu_research::compare;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    collections::BTreeMap,
    env,
    fs::{self, File},
    io::{self, BufRead, BufReader, Write},
    path::Path,
};
type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

#[derive(Debug, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
struct Entry {
    bytes: u64,
    sha256: String,
    columns: Option<Vec<String>>,
}
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Manifest {
    schema: u32,
    game: String,
    build: String,
    files: BTreeMap<String, Entry>,
}
#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
enum Kind {
    Observed,
    Reconstructed,
    Hypothesis,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Evidence {
    game: String,
    build: String,
    file: String,
    sha256: String,
    kind: Kind,
    claim: String,
    source: String,
}

fn inventory(base: &Path, dir: &Path, files: &mut BTreeMap<String, Entry>) -> Result<()> {
    for item in fs::read_dir(dir)? {
        let item = item?;
        let path = item.path();
        let ty = item.file_type()?;
        if ty.is_symlink() {
            continue;
        }
        #[cfg(windows)]
        {
            use std::os::windows::fs::MetadataExt;
            if item.metadata()?.file_attributes() & 0x400 != 0 {
                continue;
            }
        }
        if ty.is_dir() {
            inventory(base, &path, files)?;
            continue;
        }
        if !ty.is_file() {
            continue;
        }
        let name = path
            .strip_prefix(base)?
            .to_str()
            .ok_or("Non-UTF8 filename")?
            .replace(std::path::MAIN_SEPARATOR, "/");
        let columns = if path
            .extension()
            .is_some_and(|s| s.eq_ignore_ascii_case("tsv"))
        {
            let mut line = String::new();
            BufReader::new(File::open(&path)?).read_line(&mut line)?;
            Some(
                line.trim_start_matches('\u{feff}')
                    .trim_end_matches(['\n', '\r'])
                    .split('\t')
                    .map(String::from)
                    .collect(),
            )
        } else {
            None
        };
        let mut digest = Sha256::new();
        let bytes = io::copy(&mut File::open(&path)?, &mut digest)?;
        files.insert(
            name,
            Entry {
                bytes,
                sha256: format!("{:x}", digest.finalize()),
                columns,
            },
        );
    }
    Ok(())
}

fn read(path: &str) -> Result<Manifest> {
    let m: Manifest = serde_json::from_reader(File::open(path)?)?;
    if m.schema != 1
        || m.game.trim().is_empty()
        || m.build.trim().is_empty()
        || m.files.values().any(|e| {
            e.sha256.len() != 64
                || !e
                    .sha256
                    .bytes()
                    .all(|c| c.is_ascii_hexdigit() && !c.is_ascii_uppercase())
        })
    {
        return Err("Invalid manifest or unsupported schema".into());
    }
    Ok(m)
}
fn write(out: &str, value: &impl Serialize) -> Result<()> {
    let mut data = serde_json::to_vec_pretty(value)?;
    data.push(b'\n');
    File::create_new(out)?.write_all(&data)?;
    Ok(())
}
fn check(m: &Manifest, e: Evidence) -> Result<()> {
    let _ = e.kind;
    if e.game != m.game
        || e.build != m.build
        || e.claim.trim().is_empty()
        || e.source.trim().is_empty()
        || !m.files.get(&e.file).is_some_and(|v| v.sha256 == e.sha256)
    {
        return Err(
            "Evidence needs a claim, source and matching game, build, path and digest".into(),
        );
    }
    Ok(())
}

fn main() -> Result<()> {
    let args = env::args().skip(1).collect::<Vec<_>>();
    match args.iter().map(String::as_str).collect::<Vec<_>>().as_slice(){
 ["doctor"]=>{
 for (key,bin) in [("GHIDRA_INSTALL_DIR",if cfg!(windows){"support/analyzeHeadless.bat"}else{"support/analyzeHeadless"}),("JAVA_HOME",if cfg!(windows){"bin/java.exe"}else{"bin/java"})] {
 let ready=env::var_os(key).is_some_and(|p|Path::new(&p).join(bin).is_file());
 println!("{key}: {}",if ready{"ready"}else{"unavailable (optional)"});
 }
 println!("Inventory, comparison and evidence checks use the standalone CLI.");Ok(())
 },
 ["inventory",game,build,dir,out]=>{
 if game.trim().is_empty()||build.trim().is_empty(){return Err("Specify game and build".into())}
 let dir=Path::new(dir).canonicalize()?;
 let output=std::path::absolute(out)?.parent().ok_or("Missing output parent")?.canonicalize()?;
 if output.starts_with(&dir){return Err("Keep the manifest outside the input directory".into())}
 let mut files=BTreeMap::new();inventory(&dir,&dir,&mut files)?;
 write(out,&Manifest{schema:1,game:game.to_string(),build:build.to_string(),files})
 },
 ["compare",a,b,out]=>{
 let a=read(a)?;let b=read(b)?;
 if a.game!=b.game{return Err("Cannot compare different games".into())}
 let changes:Vec<_>=compare(&a.files,&b.files).filter(|(_,s,..)|*s!="unchanged").map(|(name,status,old,new)|serde_json::json!({"file":name,"status":status,"old":old,"new":new})).collect();
 write(out,&serde_json::json!({"game":a.game,"old":a.build,"new":b.build,"changes":changes}))
 },
 ["verify",manifest,evidence]=>{check(&read(manifest)?,serde_json::from_reader(File::open(evidence)?)?)?;println!("Evidence linked to manifest. The claim still needs review.");Ok(())},
 _=>Err("Usage: emu-research doctor | inventory GAME BUILD DIR OUT | compare OLD NEW OUT | verify MANIFEST EVIDENCE".into())
 }
}
