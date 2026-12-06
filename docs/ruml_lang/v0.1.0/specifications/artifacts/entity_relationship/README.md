# RUML Language - v0.1.0 - Specification - Diagram - entity_relationship

## Keyword List

- entity_relationship
- title
- body
- one_to_one
- one_to_many
- many_to_many
- o2o
- o2m
- m2m
- arrow
- a
- both_ways_arrow
- ba

## Template

- diagram_title: alpha-numeric with whitespaces. no new lines.
- relationship_type
  - one_to_one
  - one_to_many
  - many_to_many
  - o2o
  - o2m
  - m2m
  - arrow
  - a
  - both_ways_arrow
  - ba
- relationship_type_line_string: alpha-numeric with whitespaces. no new lines
- entity_name: the name given to an entity previously define
- entity_attribute_name: entity's attribute name from an entity previously define

```
entity_relationship {
  title = "<diagram_title>"
  body {
    <entity_name> <relationship_type> <entity_name> "<relationship_type_line_string>"
    <entity_name>.<entity_attribute_name> <relationship_type> <entity_name> "<relationship_type_line_string>"
    <entity_name>.<entity_attribute_name> <relationship_type> <entity_name>.<entity_attribute_name> "<relationship_type_line_string>"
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
      all sorts of notifications
    }
    wallet_id Wallet {
      reference to a valid
      wallet instance
    }
  }
}

entity {
  name = "Wallet"
  attributes {
    balance Integer {
      amount of credits the user has
      available to spent in my system
    }
  }
}

entity {
  name = "WalletRecharge"
  attributes {
    value Integer {
      amount of credits the user has
      available to spent in my system
    }
    wallet_id Wallet {}
  }
}


entity_relationship {
  title = "Wallet Service"
  body {
    User o2o Wallet "single one always"
    Wallet o2m WalletRecharge.wallet_id "keeps the history of recharges"
  }
}
```
