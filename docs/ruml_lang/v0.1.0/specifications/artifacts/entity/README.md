this project is a transpiler or translator from ruml language to graphviz dot language

# RUML Language - v0.1.0 - Specification - Artifact - entity

## Keyword List

- entity
- attributes

## Template

- entity_name: any characters wrapped between double or single quotes. including new line.
- attribute_name: alpha-numeric and underlines string
- arbitrary_type: alpha-numeric only string

```
entity {
  name = <entity_name>
  attributes {
    <attribute_name> <arbitrary_type> {
      <attribute_meta_commentary>
    }
  }
}
```

## Examples

```
entity {
  name = "User"
  attributes {
    email String {
      we will use this to dispatch
      all sorts of noticiations
    }
  }
}
```
