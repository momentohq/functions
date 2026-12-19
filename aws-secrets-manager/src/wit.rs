wit_bindgen::generate!({
    world: "momento:functions-aws-secrets-manager/imports",
    path: [ "wit" ],
    with: {
        "momento:aws-auth/aws-auth@2.0.0": momento_functions_aws_auth::wit::momento::aws_auth::aws_auth,
    },
    generate_all,
});
