# Approved pictures

Each file here is what a fixed view should look like, drawn without a graphics card. The views are listed in [`conformance/views/views.toml`](../conformance/views/views.toml), and [document 07](../docs/tech/07-testing-and-build.md#5-golden-images) says how pictures are compared. Until the calibration it asks for has passed, a difference is advice and stops nothing.

```
cargo run --release -p conformance-views -- compare target/views
```

This draws every view in about a minute and prints how far each is from its picture here. A worst window over 0.01 is over the image limit. The number says that something changed, not that it looks worse: a picture that is 1/255 brighter everywhere is over it too. For every view that changed at all, `target/views` also gets a sheet: this picture, the new one, and where they differ.

**A change is meant or it is a fault.** If you meant it, put the sheets where the reviewer finds them and say what changed. The reviewer or the technical director looks, and then replaces the pictures in a change of its own, because this folder is protected:

```
cargo run --release -p conformance-views -- approve target/views
```

The author of a change never approves its pictures. `driver.txt` names the driver that drew them. With another driver, or on a processor that isn't a 64-bit Intel or AMD one, a few pixels may differ by themselves ([evidence](../docs/tech/evidence/x04-software-pictures.md)).
