wit_bindgen::generate!({
    world: "momento:event-function/event@1.0.0",
    path: [
        "wit",
    ],
    with: {
        "momento:bytes/bytes@2.0.0": momento_functions_bytes::wit::momento::bytes::bytes,
    },
    default_bindings_module: "momento_functions_guest_event::wit",
    export_macro_name: "export_event_function",
    pub_export_macro: true,
});
