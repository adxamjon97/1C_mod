use cxx_qt_build::{CxxQtBuilder, QmlModule};

fn main() {
    CxxQtBuilder::new_qml_module(QmlModule::new("OnecMod"))
        .qt_module("Quick")
        .file("src/backend.rs")
        .build();
}
