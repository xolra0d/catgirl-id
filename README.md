Catgirl-ID
---

Alternative to GNU Build-ID, this binary provides any file with unique
(if we assume image returned from nekos.moe is unique) 512bit
identifier.

Source file (src/main.rs) is signed with CatgirlID.

## Usage
```bash
catgirl-id -h # print help message
catgirl-id path/to/file # if file contains catgirl-id, then prints hash. otherwise injects catgirl-id
catgirl-id -epath/to/file # extracts catgirl image to "path/to/file.catgirl.{{img_ext}}"
```

