wit_bindgen::generate!({
    world: "momento:valkey/imports@3.0.0",
    path: [ "wit" ],
    with: {
        "momento:bytes/bytes@2.0.0": momento_functions_bytes::wit::momento::bytes::bytes,
    },
});
