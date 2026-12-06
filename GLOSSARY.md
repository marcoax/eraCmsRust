# eraCms (Rust)

The Rust port of eraCms. Terms are adopted from the PHP eraCms glossary as they enter scope.

## Access

**Admin User**:
An operator of the administration interface, an identity separate from any website user, with its own credentials and its own session.
_Avoid_: Admin, backend user, User (alone)

**Admin Path**:
The installation-specific URL prefix through which the administration interface, including its login, is reached.
_Avoid_: Admin URL, backend path

## Website

**Home**:
The website's entry page, showing the latest published Articles.
_Avoid_: Homepage, landing, index
