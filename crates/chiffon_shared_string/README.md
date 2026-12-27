# chiffon_shared_string

`SharedString` is an immutable string that is cheap to clone. Use it when
several views or tasks need to own the same text without copying a long
string each time.

```rust
use chiffon_shared_string::SharedString;

let title = SharedString::from(format!("Document {}", 42));
let tab_label = title.clone();
assert_eq!(tab_label.as_str(), "Document 42");
```

For string literals, `SharedString::new_static("Untitled")` works in a
constant. [Chiffon](https://chiffon.rs) also re-exports this type as `chiffon::SharedString`.

[API reference](https://docs.rs/chiffon_shared_string)
