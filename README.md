# RUML

- this project
  - provides the specification for the RUML languague
  - implements a cli based transpiler for ruml language convert to the graphviz dot language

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
