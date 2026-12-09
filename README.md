Catgirl-ID
---

Alternative to GNU Build-ID, this binary provides any file with unique
(if we assume image returned from nekos.moe is unique) 512bit
identifier.

Source file (src/main.rs) is signed with CatgirlID.
As of 09.12.2026, to compile project you have to manually remove
invalid utf-8 and all later bytes from source file. This is because .rs
file format is not good enough and assumes full file is for source code
exclusively. Bad format.

It does not break ELF files, since `ld` reads only required sections and
does not assume full file is for executable only. Good format.

## Usage
```bash
catgirl-id -h # print help message
catgirl-id path/to/file # if file contains catgirl-id, then prints hash. otherwise injects catgirl-id
catgirl-id -epath/to/file # extracts catgirl image to "path/to/file.catgirl.{{img_ext}}"
```

