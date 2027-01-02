# Product tour

Start in the eraCmsRust admin, learn how to manage content, then explore the public website. You do not need to install anything.

The screenshots come from a beta installation with the Dummy profile, which adds sample content in English and Italian. Select an image to open it at full size.

1. [Start from the Dashboard](#start-from-the-dashboard)
2. [Find and update News](#find-and-update-news)
3. [Create a Page](#create-a-page)
4. [Edit a Page and its translations](#edit-a-page-and-its-translations)
5. [Add images and documents](#add-images-and-documents)
6. [Edit the SEO fields](#edit-the-seo-fields)
7. [Edit in a dialog](#edit-in-a-dialog)
8. [Users, roles and permissions](#users-roles-and-permissions)
9. [Explore the website](#explore-the-website)

## Start from the Dashboard

**Task: open a section or add something new.**

[![Dashboard with a search box, group buttons and a card for each section. The Pages card shows 11 items, News shows 3](images/dashboard.webp)](images/dashboard.webp)

Select a card to open the section's list. Where the card shows a **+**, select it to add an item directly.

To find a section, type in **Type a word to filter ...** or choose a group, such as **Cms** or **Communications**. The menu on the left leads to the same sections from every screen.

## Find and update News

**Task: find a news item and change it from the list.**

[![News list with three items. Above the table are filters by date, title and tag. Each row has an image, an Active switch, a Sort field and buttons to edit or delete](images/news-list.webp)](images/news-list.webp)

Narrow the list by date range, title or tag, then select **Search**. Select a column heading to sort by it.

You can make two changes directly in the list.

- **Active** saves immediately. Turn it off to hide the item. Turn it on to publish in each language that has a title. If you set a future publication date, the item stays hidden until that date.
- **Sort** saves the number when you press Enter or leave the field. Select the **Sort** column heading to order the admin list by that number. The admin list defaults to publication date. The website always shows the newest items first.

Use the pencil to edit everything else or **New** to add an item.

Select **Export** and choose **CSV** or **Excel** to download all matching news items across every page, in the current sort order.

## Create a Page

**Task: add a new page to the website.**

[![Empty form for a new page on the Content tab, with an EN and IT switch, the Parent, Color, Template, Menu title, Title, Subtitle and Slug fields, and a text editor for the description](images/pages-new.webp)](images/pages-new.webp)

The admin calls these items **Pages**. The installation guide and technical documentation call them **Articles**.

Select **+** on the **Pages** card of the Dashboard, or **New** in the Pages list. Write the **Title**, the only field marked as required, and the text in **Description**. If you leave **Slug** empty, it is created from the title.

A new page starts hidden. Turn on **Active** further down the form when it is ready for visitors, then select **Save**. The **Media** tab appears after the first save.

## Edit a Page and its translations

**Task: update a page in each language.**

[![Editor of the page About eraCmsRust on the Content tab, with an EN and IT switch, the Parent, Menu title, Title, Subtitle and Slug fields, and a text editor for the description](images/pages-editor.webp)](images/pages-editor.webp)

Open **Pages**, then the page you want. In the **Content** tab, **EN** and **IT** switch between the languages of the page. Each language has its own title, slug (the last part of the page's address) and text.

If a translation has no title, visitors cannot see the page in that language. The website does not substitute the text from another language.

Use **Parent** to place the page under another one. In the Dummy profile, for example, **Getting started** sits under the page with the English slug `company`, so its address is `/en/company/getting-started`.

Select **Save** to keep your changes, and **Preview** to see the page on the website.

## Add images and documents

**Task: give a page a gallery or a file to download.**

[![Media tab of the page About eraCmsRust, with three media types, an upload area, an images gallery with two images and a docs gallery with one PDF](images/pages-media.webp)](images/pages-media.webp)

Open the **Media** tab of a page. If you want to group the files, choose a **Media Type** such as **Header slider** or **Media gallery**. Then drop your files in the upload area or select **browse**.

Images go to the **Images gallery** and files such as PDFs to the **Docs gallery**. Drag an item by its handle to reorder it, use **Published** to show or hide an image, and the pencil to edit its details. The gray images are the placeholders of the sample content.

## Edit the SEO fields

**Task: choose how a page appears in search results.**

[![SEO tab of the page About eraCmsRust in English, with a Seo Title of 47 characters out of 65, a Seo description of 133 out of 160 and the Hide from search engines switch turned off](images/pages-seo.webp)](images/pages-seo.webp)

Open the **SEO** tab and choose a language. Write a **Seo Title** and a **Seo description**: the counters show how much of the suggested length you have used. Turn on **Hide from search engines** to ask search engines not to list the page in that language.

If you leave a field empty, the page uses its own title or description instead. The sample content leaves them empty: the text in the screenshot is an example.

## Edit in a dialog

**Task: change a short item without leaving its list.**

[![Dialog titled EDIT - Settings: MENU_TYPE over the Settings list, with the Domain, Key, Value and Description fields and the Cancel and Save buttons](images/settings-modal.webp)](images/settings-modal.webp)

Some sections with short forms, such as **Settings**, open in a dialog over the list. Open **Tools**, then **Settings**, and select the pencil of a row. Here the **Value** of `MENU_TYPE` chooses the style of the website menu.

Select **Save** to keep the change or **Cancel** to close the dialog. The list stays where you left it. **New** and the copy button open the same kind of dialog.

## Users, roles and permissions

**Task: assign roles to an administrator account.**

[![Admins dialog for operator@example.com with the Role menu open and admin selected](images/admin-roles.webp)](images/admin-roles.webp)

Open **Tools** → **Admins** and select the pencil next to an account. In **Role**, select one or more roles, then choose **Save**.

Developers define permissions in code for sections, actions, list columns, filters and individual form fields. For example, users with the **user** role can edit existing Widgets, but only a superuser can create, copy or delete them.

Form fields can have separate rules for reading and writing. The **Role** field itself is visible and editable only to administrators with the **su** or **admin** role.

## Explore the website

[![English homepage with the first slide, the language switch, the menu button and the Welcome to eraCmsRust section](images/website-home.webp)](images/website-home.webp)

On the English homepage, select **About eraCmsRust** on the first slide to visit the project page. Use the menu in the top right to explore the site, or select **IT** to switch to Italian.

The welcome text below the slides comes from **Home**. To change it, open **Pages** in the admin and [edit the page in each language](#edit-a-page-and-its-translations).

## Next steps

- [Install eraCmsRust](installation.md) and choose the **Dummy** profile to try these screens yourself.
- [See how an AI coding assistant adds a section](walkthroughs/add-an-admin-section.md) to the admin.
- [Go back to the README](../README.md).
