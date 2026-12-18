wit_bindgen::generate!({
    world: "momento:functions-cache/imports",
    path: [ "wit" ],
    with: {
        "momento:bytes/bytes@2.0.0": momento_functions_bytes::wit::momento::bytes::bytes,
    },
    generate_all,
});
