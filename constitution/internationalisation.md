# Internationalisation rules

Part of the [engineering constitution](rules.md); its conventions apply here.

**Product text** is wording the product ships and a person is shown, through anything they operate it with, whether a critical journey uses it or not, or in a message it sends them. Where it is stored does not matter: seed data and templates the repository holds count. What a person typed, data the product did not ship, a model's output, another party's content, logs, identifiers and output a surface description marks as read by programs do not. A **catalog** holds the product texts of one language, each under a key, where [layout](layout.md) puts it. The **source language** is the first one declared. The **pseudolocale** is generated from the source catalog: every text marked, accented and at least 40 % longer.

`docs/product.md` declares the languages under `Quality Requirements`, as `Languages: en, es-ES`: valid [BCP 47](https://www.rfc-editor.org/info/bcp47) tags. A catalog for an undeclared language is allowed and not checked: it is added first and declared after, because `docs/product.md` does not change with `src/` (DOC-8).

| id | class | phase | measure | limit |
|---|---|---|---|---|
| I18N-1 | A | pr | text read or written in an encoding other than UTF-8 or in the machine's default, except one an external contract declares | 0 |
| I18N-2 | A | pr | a surface input of free text, a string its description restricts to no set or pattern, whose value the product returns, with no test that accented, non-Latin and beyond-BMP characters come back canonically equivalent | 0 |
| I18N-3 | A | pr | a string input the product looks up or keeps unique by, with no test that two canonically equivalent Unicode forms of it are the same value | 0 |
| I18N-4 | A | pr | a date and time stored or exchanged whose type or format does not fix its offset from UTC, unless an external contract declares it or it is a civil time kept with its IANA time zone; a future civil time a person picks kept without that zone | 0 |
| I18N-5 | A | pr | a test that fails when the test run sets time zone `Pacific/Chatham` and locale `tr-TR` | 0 |
| I18N-6 | A | pr | a product with product text and no `Languages:` line of valid BCP 47 tags under `Quality Requirements` in `docs/product.md` | 0 |
| I18N-7 | A | hook | a product text that is not from a catalog; product wording passed into a catalog text as a variable, or a sentence assembled in code from pieces; a plural form chosen in code; a date, quantity or amount of money meant for a person to read, shown without the locale's formatting | 0 |
| I18N-8 | A | pr | a declared language lacking a text of the source, or with different variables in it, or lacking in a plural text a category CLDR gives the language | 0 |
| I18N-9 | A | rc | a critical journey that does not complete in the pseudolocale, or shows there a product text that does not come from it, or cuts one off | 0 |
| I18N-10 | A | rc | with more than one language, a person whose preference matches a declared one, as CLDR language matching does, is not shown it, or one whose preference matches none is not shown the source language; no e2e shows both | 0 |
| I18N-11 | C | rc | translation rubric over every key whose source or translation changed since the last final release, every key if there is none: accuracy, terminology of `Domain Terminology`, language conventions, locale conventions, style; scored 0/1/2 with cited evidence | any 0 blocks |

I18N-5 is how the tests run, not a second run: `tr-TR` changes case mapping and the decimal separator, and `Pacific/Chatham` has a 45 minute offset and daylight saving. I18N-9 is one more run of the critical journeys. Plural categories are those of [CLDR](https://cldr.unicode.org/index/cldr-spec/plural-rules), in the version the adapter pins; offsets and time zones are written as in [RFC 3339](https://www.rfc-editor.org/rfc/rfc3339) and [RFC 9557](https://www.rfc-editor.org/rfc/rfc9557). The error types of I18N-11 are some of those of ISO 5060:2024; layout is checked by I18N-9. The first complete judge run of a release candidate digest decides I18N-11; it is not run again.

Not-assessed: a user interface or way of messaging with no adapter; a string input a surface description does not mark as looked up or not; a date and time input it does not mark as an instant or a civil time; a criterion with no evidence to score it on. I18N-11 blocks under the calibration convention of the judge rules. I18N-7 and I18N-9 accept an exception only for text another party supplies and the product cannot change: the subject is one occurrence, and the expiry date is at most 180 days ahead.

## Adapters

A user interface adapter states how catalogs, product texts and formatting calls are recognised, how the pseudolocale is built and selected, how its drivers find elements in any language, how untranslated and cut off text is found, and where a person's preference comes from. A surface adapter states how a description marks strings the product looks up, civil times and output read by programs. A runtime adapter states which mechanisms send a message to a person. A store adapter states how stored dates and times are recognised. A language adapter states which calls read or write text or take a locale or a time zone, how a test run sets both, and which CLDR version applies.
