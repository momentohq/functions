wit_bindgen::generate!({
    world: "momento:serverless-cache/imports@1.0.0",
    path: [ "wit" ],
    with: {
        "momento:bytes/bytes@2.0.0": momento_functions_bytes::wit::momento::bytes::bytes,
    },
    generate_all,
});
