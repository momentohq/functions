wit_bindgen::generate!({
    world: "momento:functions-cache-list/imports",
    path: [ "wit" ],
    with: {
        "momento:bytes/bytes@2.0.0": momento_functions_bytes::wit::momento::bytes::bytes,
        "momento:serverless-cache/types@1.0.0": momento_functions_serverless_cache::wit::momento::serverless_cache::types,
    },
    generate_all,
});
