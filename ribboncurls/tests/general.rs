#[test]
fn test_output_unicode() {
    let template = r#"Url is: {{url}}!"#;
    let data = r#"{"url": "https://github.com"}"#;
    let result = ribboncurls::render(template, data, None).unwrap();

    assert_eq!(result, "Url is: https://github.com!");
}

#[test]
fn test_complex_template() {
    let template = r#"
        Name: {{name}} {{surname}}
        Admin: {{#admin}}YES{{/admin}}{{^admin}}NO{{/admin}}
        Interests:
        {{#interests}}
            - {{name}} ({{description}})
        {{/interests}}
        Favorite Animals: 
            {{#favorite_animals}}
            - {{.}}
            {{/favorite_animals}}

        {{#contact}}
        Contact Info:
            Phone: {{phone}}
            Email: {{email}}
        {{/contact}}

        Bio: {{bio}}
        Raw bio: {{{bio}}}
        Special chars: {{{special_chars}}}
        Escaped chars: {{special_chars}}
    "#
    .trim();

    let data = r#"
        name: Tinted
        surname: Theming
        admin: true
        favorite_animals:
          - Dog
          - Cat
          - Mouse
        interests:
          - name: "Rust Programming"
            description: "Systems programming"
          - name: "Music"
            description: "Playing guitar"
        contact:
          phone: "123-456-7890"
          email: "some@email.com"
        bio: |
          Line1
          Line2
          Line3
        special_chars: "<script>alert('xss');</script>"
    "#;
    let expected = r#"
        Name: Tinted Theming
        Admin: YES
        Interests:
            - Rust Programming (Systems programming)
            - Music (Playing guitar)
        Favorite Animals: 
            - Dog
            - Cat
            - Mouse

        Contact Info:
            Phone: 123-456-7890
            Email: some@email.com

        Bio: Line1
Line2
Line3

        Raw bio: Line1
Line2
Line3

        Special chars: <script>alert('xss');</script>
        Escaped chars: &lt;script&gt;alert(&#39;xss&#39;);&lt;/script&gt;
    "#
    .trim();

    let result = ribboncurls::render(template, data, None).unwrap();

    assert_eq!(result, expected);
}

#[test]
fn comments() {
    let template = "<div>{{ ! some # comment }}{{text}}</div><p>An {{ fruit }}{{!-- A comment with symbols |}# --}} is a good fruit.</p>";
    let data = r#"
        text: Some content
        fruit: orange"#;
    let rendered = ribboncurls::render(template, data, None).unwrap();

    assert_eq!(
        &rendered,
        "<div>Some content</div><p>An orange is a good fruit.</p>"
    );
}

#[test]
fn escaped_and_unescaped_vars() {
    let data = r#"html: <html><a href="">'content'</a></html>"#;
    let template = "Escaped: This is some {{html}}\nUnescaped: This is some {{& html}}";
    let rendered = ribboncurls::render(template, data, None).unwrap();

    assert_eq!(
        rendered,
        r#"Escaped: This is some &lt;html&gt;&lt;a href=&quot;&quot;&gt;&#39;content&#39;&lt;/a&gt;&lt;/html&gt;
Unescaped: This is some <html><a href="">'content'</a></html>"#
    );
}

#[test]
fn renders_with_empty_data() {
    let template = "This is pretty silly, but why not?";
    let rendered = ribboncurls::render(template, "", None).unwrap();

    assert_eq!(rendered, "This is pretty silly, but why not?");
}

#[test]
fn sections_from_bool() {
    let template = "Hello!{{#secret}} This is a secret!{{/secret}}";

    let data_show = "secret: true";
    let data_hide = "secret: false";
    let template_show = ribboncurls::render(template, data_show, None).unwrap();
    let template_hide = ribboncurls::render(template, data_hide, None).unwrap();

    assert_eq!(template_show, "Hello! This is a secret!");
    assert_eq!(template_hide, "Hello!");
}

#[test]
fn inverse_sections() {
    let template = "Hello!{{^secret}} This is NOT a secret!{{/secret}}";
    let data_show = "secret: true";
    let data_hide = "secret: false";
    let template_show = ribboncurls::render(template, data_show, None).unwrap();
    let template_hide = ribboncurls::render(template, data_hide, None).unwrap();

    assert_eq!(template_show, "Hello!");
    assert_eq!(template_hide, "Hello! This is NOT a secret!");
}

#[test]
fn can_render_inverse_sections_for_empty_strs() {
    let template = "Hello {{name}}{{^name}}Anonymous{{/name}}!";
    let data_named = "name: Maciej";
    let data_unnamed = r#"name: """#;
    let template_named = ribboncurls::render(template, data_named, None).unwrap();
    let template_unnamed = ribboncurls::render(template, data_unnamed, None).unwrap();

    assert_eq!(template_named, "Hello Maciej!");
    assert_eq!(template_unnamed, "Hello Anonymous!");
}

#[test]
fn contextual_data_in_sequence() {
    let template = "{{name}}:{{#fruits}} {{name}}{{/fruits}}";
    let data = r#"
        name: Some fruits are
        fruits:
            - name: orange
            - name: banana
        "#;
    let template = ribboncurls::render(template, data, None).unwrap();

    assert_eq!(template, "Some fruits are: orange banana");
}

#[test]
fn contextual_data_from_parents() {
    let template = "{{#parent}}{{child.name}}'s parent is {{parent}}.{{/parent}}";
    let data = r#"
        parent: Theming
        child: 
          name: Tinted
    "#;
    let template = ribboncurls::render(template, data, None).unwrap();

    assert_eq!(template, "Tinted's parent is Theming.");
}

#[test]
fn data_with_nested_sections() {
    let template = "{{#a}}{{#b}}{{#c}}{{.}}{{/c}}{{/b}}{{/a}}";
    let data = r#"
        a: true
        b: 0
        c: Tinted Theming!
    "#;
    let template = ribboncurls::render(template, data, None).unwrap();

    assert_eq!(template, "Tinted Theming!");
}

#[test]
fn data_property_with_dots_is_not_recognised() {
    let template = "{{a.b.c.d}}";
    let data = r#"
        a:
          b.c:
            d: Tinted Theming!
    "#;
    let template = ribboncurls::render(template, data, None).unwrap();

    assert!(template.is_empty());
}

#[test]
fn prefix_variable_with_dots_is_string_and_suffix_with_dots_is_string() {
    let template = "{{#a}}{{^b}}{{c.d.e.f}}{{/b}}{{/a}}";
    let data = r#"
        a:
          c.d:
            e.f: Tinted Theming!
        b: false
    "#;
    let template = ribboncurls::render(template, data, None).unwrap();

    assert!(template.is_empty());
}

#[test]
fn data_exists_in_parent_sections() {
    let template = "{{#a}}{{#b}}{{data.exists}}{{moredata.doesntexist}}{{/b}}{{/a}}";
    let data = r#"
        a:
          data:
            exists: true
        b:
          moredata:
            invalid: false
        moredata:
          true
    "#;
    let template = ribboncurls::render(template, data, None).unwrap();

    assert_eq!(template, "true");
}

#[test]
fn nested_inverted_section() {
    let template = "{{#a}}{{^b}}{{c}}{{/b}}{{/a}}";
    let data = r#"
        a: true
        b: false
        c: Ribboncurls!
    "#;
    let template = ribboncurls::render(template, data, None).unwrap();

    assert_eq!(template, "Ribboncurls!");
}

#[test]
fn strict_renders_when_all_variables_exist() {
    let template = "Hello, {{name}} {{{lastname}}}!";
    let data = r#"{"name": "Gillian", "lastname": "Doe"}"#;
    let options = ribboncurls::RenderOptions { strict: true };
    let result = ribboncurls::render_with_options(template, data, None, options).unwrap();

    assert_eq!(result, "Hello, Gillian Doe!");
}

#[test]
fn strict_errors_on_missing_variable() {
    let template = "Hello, {{name}}!";
    let data = r#"{"other": "value"}"#;
    let options = ribboncurls::RenderOptions { strict: true };
    let result = ribboncurls::render_with_options(template, data, None, options);

    assert!(
        matches!(result, Err(ribboncurls::RibboncurlsError::MissingData(ref name)) if name == "name")
    );
}

#[test]
fn strict_errors_on_missing_unescaped_variable() {
    let template = "Hello, {{{name}}} {{&lastname}}!";
    let data = r#"{"name": "Gillian"}"#;
    let options = ribboncurls::RenderOptions { strict: true };
    let result = ribboncurls::render_with_options(template, data, None, options);

    assert!(
        matches!(result, Err(ribboncurls::RibboncurlsError::MissingData(ref name)) if name == "lastname")
    );
}

#[test]
fn strict_errors_on_missing_dotted_variable() {
    let template = "{{a.b.c}}";
    let data = "a: { b: {} }";
    let options = ribboncurls::RenderOptions { strict: true };
    let result = ribboncurls::render_with_options(template, data, None, options);

    assert!(
        matches!(result, Err(ribboncurls::RibboncurlsError::MissingData(ref name)) if name == "a.b.c")
    );
}

#[test]
fn strict_errors_on_missing_variable_in_section() {
    let template = "{{#items}}{{name}}: {{price}}\n{{/items}}";
    let data = r#"
        items:
          - name: Apple
            price: 1
          - name: Pear
    "#;
    let options = ribboncurls::RenderOptions { strict: true };
    let result = ribboncurls::render_with_options(template, data, None, options);

    assert!(
        matches!(result, Err(ribboncurls::RibboncurlsError::MissingData(ref name)) if name == "price")
    );
}

#[test]
fn strict_errors_on_missing_variable_in_partial() {
    let template = "{{>greeting}}";
    let partials = "greeting: Hello, {{name}}!";
    let data = r#"{"other": "value"}"#;
    let options = ribboncurls::RenderOptions { strict: true };
    let result = ribboncurls::render_with_options(template, data, Some(partials), options);

    assert!(
        matches!(result, Err(ribboncurls::RibboncurlsError::MissingData(ref name)) if name == "name")
    );
}

#[test]
fn strict_renders_null_variable_as_empty() {
    let template = "Hello, {{name}}!";
    let data = "name: null";
    let options = ribboncurls::RenderOptions { strict: true };
    let result = ribboncurls::render_with_options(template, data, None, options).unwrap();

    assert_eq!(result, "Hello, !");
}

#[test]
fn strict_allows_missing_section_names() {
    let template = "{{#admin}}YES{{/admin}}{{^admin}}NO{{/admin}}";
    let data = r#"{"other": "value"}"#;
    let options = ribboncurls::RenderOptions { strict: true };
    let result = ribboncurls::render_with_options(template, data, None, options).unwrap();

    assert_eq!(result, "NO");
}

#[test]
fn non_strict_renders_missing_variable_as_empty() {
    let template = "Hello, {{name}}!";
    let data = r#"{"other": "value"}"#;
    let options = ribboncurls::RenderOptions::default();
    let result = ribboncurls::render_with_options(template, data, None, options).unwrap();

    assert_eq!(result, "Hello, !");
}
