wit_bindgen::generate!({
    world: "momento:aws-secrets/imports@2.0.0",
    path: [ "wit" ],
    with: {
        "momento:aws-auth/aws-auth@2.0.0": momento_functions_aws_auth::wit::momento::aws_auth::aws_auth,
    },
});
