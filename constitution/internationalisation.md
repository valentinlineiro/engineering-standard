# Internationalisation rules

Part of the [engineering constitution](rules.md); its conventions apply here.

**Product text** is what the product itself words and shows a person through a user interface, as [accessibility](accessibility.md) defines it, or in a message it sends them. What a person typed, stored data, a model's output, another party's content and logs are not. A **catalog** holds the product texts of one language, apart from code, each under a key. The **source language** is the first one declared. The **pseudolocale** is generated from the source catalog: every text marked, accented and at least 40 % longer.

`docs/product.md` declares the languages under `Quality Requirements`, as `Languages: en, es-ES` ([BCP 47](https://www.rfc-editor.org/info/bcp47) tags). A catalog for an undeclared language is allowed and not checked: it is added first and declared after, because `docs/product.md` does not change with `src/` (DOC-8).

| id | class | phase | measure | limit |
|---|---|---|---|---|
| I18N-1 | A | pr | text read or written in an encoding other than UTF-8 or in the machine's default, except one an external contract declares | 0 |
| I18N-2 | A | pr | a surface input of free text with no test that accented, non-Latin and beyond-BMP characters are kept and come back unchanged | 0 |
| I18N-3 | A | pr | a value a person types that the product looks up or keeps unique, with no test that two Unicode normalization forms of it are the same value | 0 |
| I18N-4 | A | pr | an instant stored or exchanged without its offset; a future time a person sets stored without its IANA time zone | 0 |
| I18N-5 | A | pr | a test that fails when the test run sets time zone `Pacific/Chatham` and locale `tr-TR` | 0 |
| I18N-6 | A | pr | a product with product text and no `Languages:` line of well-formed BCP 47 tags under `Quality Requirements` in `docs/product.md` | 0 |
| I18N-7 | A | hook | a product text that is not from a catalog; a sentence assembled in code from pieces; a date, number or amount shown without the locale's formatting | 0 |
| I18N-8 | A | pr | a declared language lacking a text of the source, or with different variables, or lacking a plural category CLDR gives it | 0 |
| I18N-9 | A | rc | a critical journey that does not complete in the pseudolocale, or shows text there that is untranslated or cut off | 0 |
| I18N-10 | A | rc | with more than one language, a person who prefers a declared one is not shown it, or one who prefers none is not shown the source language; no e2e shows both | 0 |
| I18N-11 | C | rc | translation rubric over the texts of each language changed since the last final release: accuracy, terminology of `Domain Terminology`, language conventions, locale conventions, style; scored 0/1/2 with cited evidence | any 0 blocks |

I18N-5 is how the tests run, not a second run: `tr-TR` changes case mapping and the decimal separator, and `Pacific/Chatham` has a 45 minute offset and daylight saving. I18N-9 is one more run of the critical journeys. Plural categories are those of [CLDR](https://cldr.unicode.org/index/cldr-spec/plural-rules); offsets and time zones are written as in [RFC 3339](https://www.rfc-editor.org/rfc/rfc3339) and [RFC 9557](https://www.rfc-editor.org/rfc/rfc9557). The error types of I18N-11 follow ISO 5060.

Not-assessed: a user interface or way of messaging with no adapter; a criterion with no evidence to score it on. I18N-11 blocks under the calibration convention of the judge rules. I18N-7 and I18N-9 accept an exception only for text another party supplies and the product cannot change: the subject is one occurrence, and the expiry date is at most 180 days ahead.

## Adapters

A user interface adapter, and whatever sends messages, states how catalogs, product texts and formatting calls are recognised, how the pseudolocale is built and selected, and how untranslated and cut off text is found. A language adapter states which calls read or write text or take a locale or a time zone, and how a test run sets both.
