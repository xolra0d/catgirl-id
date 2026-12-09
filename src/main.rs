/* The author disclaims copyright to this source code.  In place of
 * a legal notice, here is a blessing:
 *
 * May you do good and not evil.
 * May you find forgiveness for yourself and forgive others.
 * May you share freely, never taking more than you give.
 */

use curl::easy::Easy;
use sha2::{Digest, Sha512};
use std::fs;
use std::hint::black_box;
use std::io::{self, Write};
use std::process::ExitCode;
use std::{env, fs::OpenOptions};

const MAGIC_REV: [u8; 32] = [
    b'L', b'R', b'I', b'G', b'T', b'A', b'C', 131, 9, 109, 26, 117, 117, 253, 191, 124, 141, 128,
    97, 181, 37, 212, 161, 122, 166, 57, 108, 101, 192, 165, 145, 11,
];

const RANDOM_IMG_URL: &str = "https://nekos.moe/api/v1/random/image";
const IMG_URL: &str = "https://nekos.moe/image/";

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("error: {error}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = env::args();

    let raw_path = args
        .nth(1)
        .ok_or("use catgirl-id (-e)path/to/binary; catgirl-id -h")?;

    if raw_path == "-h" {
        eprintln!(
            r#"usage: 
catgirl-id -h # print help message
catgirl-id path/to/file # if file contains catgirl-id, then prints hash. otherwise injects catgirl-id
catgirl-id -epath/to/file # extracts catgirl image to "path/to/file.catgirl.{{img_ext}}""#
        );
        return Ok(());
    }

    if raw_path.starts_with("-e") {
        let (_, chars) = raw_path.split_at(2);
        extract(chars)?;
        return Ok(());
    }

    let bin_path = fs::canonicalize(&raw_path)?;
    let data = fs::read(&bin_path)?;

    let mut rev_rev_magic = black_box(MAGIC_REV);
    rev_rev_magic.reverse();

    if let Some(pos) = memchr::memmem::rfind(&data, &rev_rev_magic) {
        let payload = &data[pos + rev_rev_magic.len()..];
        let (_, img) = split_payload(payload).ok_or("corrupted file")?;

        println!("CatgirlID[sha512]={}", hex::encode(Sha512::digest(img)));
        return Ok(());
    }

    let (img, ext) = download_new_img()?;

    let mut tmp_name = bin_path.file_name().expect("opened from file").to_owned();
    tmp_name.push(".catgirled");

    let tmp = bin_path.with_file_name(tmp_name);

    let mut f = OpenOptions::new().write(true).create_new(true).open(&tmp)?;
    let result: Result<(), Box<dyn std::error::Error>> = (|| {
        f.set_permissions(fs::metadata(&bin_path)?.permissions())?;
        f.write_all(&data)?;
        f.write_all(&rev_rev_magic)?;
        f.write_all(&[ext.len() as u8])?;
        f.write_all(ext.as_bytes())?;
        f.write_all(&(img.len() as u64).to_le_bytes())?;
        f.write_all(&img)?;
        f.sync_all()?;
        drop(f);
        fs::rename(&tmp, &bin_path)?;
        Ok(())
    })();

    if result.is_err()
        && let Err(error) = fs::remove_file(&tmp)
    {
        eprintln!(
            "failed to remove temp file (path={}): {error}",
            tmp.display()
        );
    }

    result
}

fn download_new_img() -> Result<(Vec<u8>, &'static str), Box<dyn std::error::Error>> {
    let mut buf: Vec<u8> = Vec::new();
    let mut easy = Easy::new();

    easy.url(RANDOM_IMG_URL)?;
    easy.follow_location(true)?;
    easy.fail_on_error(true)?;

    {
        let mut transfer = easy.transfer();
        transfer.write_function(|data| {
            buf.extend_from_slice(data);
            Ok(data.len())
        })?;
        transfer.perform()?;
    }

    let s = String::from_utf8(buf)?;

    let json_res = json::parse(&s)?;
    if !json_res.is_object() {
        return Err(format!("returned value is not an object!. val: {json_res}").into());
    }
    let err_msg = &json_res["message"];
    if let Some(err_msg) = err_msg.as_str() {
        return Err(err_msg.into());
    }

    let imgs = &json_res["images"];
    if imgs.is_empty() || !imgs.is_array() {
        return Err("no image was provided in request".into());
    }
    let img = &imgs[0]["id"];
    let id = match img.as_str() {
        Some(id) => id,
        None => return Err("no image id was provided in request".into()),
    };

    let mut image_url = String::from(IMG_URL);
    image_url.push_str(id);

    let mut catgirl = Vec::new();

    easy.url(&image_url)?;
    easy.follow_location(true)?;
    easy.fail_on_error(true)?;

    {
        let mut transfer = easy.transfer();
        transfer.write_function(|data| {
            catgirl.extend_from_slice(data);
            Ok(data.len())
        })?;
        transfer.perform()?;
    }

    let content_type = easy
        .content_type()?
        .map(|s| s.to_string())
        .ok_or("no content type provided")?;

    let ext = ext_from_content_type(&content_type).ok_or("no content type fitting obvious")?;

    Ok((catgirl, ext))
}

fn ext_from_content_type(ct: &str) -> Option<&'static str> {
    match ct.split(';').next()?.trim().to_ascii_lowercase().as_str() {
        "image/png" => Some("png"),
        "image/jpeg" | "image/jpg" => Some("jpg"),
        "image/gif" => Some("gif"),
        "image/webp" => Some("webp"),
        _ => None,
    }
}

fn extract(path: &str) -> io::Result<()> {
    let data = fs::read(path)?;

    let mut rev_rev_magic = black_box(MAGIC_REV);
    rev_rev_magic.reverse();

    let pos = memchr::memmem::rfind(&data, &rev_rev_magic)
        .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "no catgirl found in binary:("))?;

    let payload = &data[pos + rev_rev_magic.len()..];
    let (ext, img) = split_payload(payload)
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "corrupted file"))?;

    let out = format!("{path}.catgirl.{ext}");

    let mut f = OpenOptions::new().write(true).create_new(true).open(&out)?;
    f.write_all(img)?;
    f.sync_all()?;

    println!("extracted catgirl to {out}");
    Ok(())
}

fn split_payload(payload: &[u8]) -> Option<(&str, &[u8])> {
    let (&ext_len, rest) = payload.split_first()?;
    let (ext, rest) = rest.split_at_checked(ext_len as usize)?;

    let (len_bytes, img) = rest.split_at(8);
    let img_len = u64::from_le_bytes(len_bytes.try_into().ok()?);
    if img.len() as u64 != img_len {
        return None;
    }

    Some((std::str::from_utf8(ext).ok()?, img))
}
