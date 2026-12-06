# RUML

- this project
  - provides the specification for the RUML languague
  - implements a cli based transpiler for ruml language convert to the graphviz dot language
  - converts the generated `.dot` files to images (png, svg, pdf, ...) using the graphviz `neato` command

## Usage

- checks if there is syntax problems with your `.ruml` files in the current directory only

```
ruml check
```

- checks if there is syntax problems with your `.ruml` files in the current directory and sub-directories recursively

```
ruml check --recursively
```

- transpile/translates/converts all `.ruml` files to `.dot` files in the current directory

```
ruml
```

- transpile/translates/converts all `.ruml` files to `.dot` files in the current directory sub-directories recursively

```
ruml --recursively
```


- transpile/translates/converts all `.ruml` files to `.dot` files in the current directory and writes them (dot files) in a specific directory

```
ruml --output ./output_folder
```

- transpile/translates/converts all `.ruml` files to `.dot` files in the current directory sub-directories recursively and writes them (dot files) in a specific directory

```
ruml --recursively --output ./output_folder
```

## Converting `.dot` files to images

`dot-to-image` is a wrapper around the graphviz `neato` command. It requires graphviz to be installed and `neato` to be available in your `PATH`. If `neato` is not found, ruml prints a message explaining that it must be installed.

ruml writes the position of every entity in the `.dot` file, so the files must be drawn with `neato` (plain `dot` ignores the positions). This subcommand does that for you.

- converts all `.dot` files in the current directory to `png` images in the current directory

```
ruml dot-to-image
```

- converts all `.dot` files in the current directory to a specific image format (`--format` defaults to `png`)

```
ruml dot-to-image --format svg
```

- converts all `.dot` files in the current directory and writes the images in a specific directory (`--output` defaults to the current directory)

```
ruml dot-to-image --output ./images
```

- converts all `.dot` files in the current directory and sub-directories recursively. each image is written next to its `.dot` file

```
ruml dot-to-image --recursively
```

- all options together. with `--output` the sub-directory structure is kept inside the output directory (`./images/sub/a.svg`)

```
ruml dot-to-image --recursively --format svg --output ./images
```

Any output format supported by your graphviz installation can be used with `--format` (see `neato -T?`).

### Installing graphviz

| System | Command |
| --- | --- |
| macOS | `brew install graphviz` |
| Debian / Ubuntu | `sudo apt install graphviz` |
| Fedora | `sudo dnf install graphviz` |
| Windows | `winget install graphviz` |
| other | https://graphviz.org/download/ |
