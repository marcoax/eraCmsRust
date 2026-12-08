# eraCms (Rust)

The Rust port of eraCms. Terms are adopted from the PHP eraCms glossary as they enter scope.

## Access

**Admin User**:
An operator of the administration interface, an identity separate from any website user, with its own credentials and its own session.
_Avoid_: Admin, backend user, User (alone)

**First Administrator**:
The initial Admin User of a new installation, created explicitly by whoever installs it, with the `su` role and credentials chosen at that moment. It exists only while no other Admin User does.
_Avoid_: Default administrator, seeded administrator

**Password Policy**:
The single criterion every password must satisfy, wherever it is set. An installation may raise its minimum length, never below ten characters.
_Avoid_: Password regex, password rules

**Admin Path**:
The installation-specific URL prefix through which the administration interface, including its login, is reached.
_Avoid_: Admin URL, backend path

## Content

**Article**:
A page of website content, always carrying its text in the website language. An Article may sit under another Article, forming a hierarchy without cycles; an Article with children cannot be deleted.
_Avoid_: Page, post

**Published**:
The state of an Article an operator has made active, and so visible on the website. There is no publication date: an Article is Published or not.
_Avoid_: Active, online, visible

## Website

**Home**:
The website's entry page, showing the one Article whose slug is `home`. While that Article is missing or not Published, the entry page shows a "coming soon" notice instead.
_Avoid_: Homepage, landing, index
