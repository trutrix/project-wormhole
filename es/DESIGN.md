# Design


### Objects
- Groups and Records are considered objects
- WRLD, CELL, QUST groups have sub groups
  - We should parse these group's content as objects to maximize compatability between versions


- `ESObject` is the common interface. A group holds its content as a list of objects, whatever its label is
- A record that can't be parsed becomes `ESRecordTyped::Unhandled`, so one bad record doesn't stop the plugin
