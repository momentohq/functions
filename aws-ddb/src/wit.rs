wit_bindgen::generate!({
    world: "momento:functions-aws-ddb/imports",
    path: [ "wit" ],
    with: {
        "momento:aws-auth/aws-auth@2.0.0": momento_functions_aws_auth::wit::momento::aws_auth::aws_auth,
        "momento:bytes/bytes@2.0.0": momento_functions_bytes::wit::momento::bytes::bytes,
    },
    generate_all,
});
