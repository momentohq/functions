wit_bindgen::generate!({
    world: "momento:functions-aws-auth/imports",
    path: [ "wit" ],
    generate_all,
    // The retry types are used by the AWS client constructors, not by aws-auth itself.
    generate_unused_types: true,
});
