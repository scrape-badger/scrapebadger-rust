# ExtractRequest

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**url** | **String** | The page to fetch. | 
**wait_for** | Option<**String**> | CSS selector to wait for before capturing (browser render). | [optional]
**country** | Option<**String**> | Proxy exit country (ISO code). | [optional]
**proxy_tier** | Option<**String**> | Proxy pool: simple, premium or ultra. | [optional][default to Simple]
**extract_rules** | Option<[**std::collections::HashMap<String, serde_json::Value>**](serde_json::Value.md)> | Field -> CSS/XPath selector, e.g. {\"title\": \"h1\", \"links\": {\"selector\": \"a::attr(href)\", \"all\": true}}. A selector starting with \"/\" or \"(\" is XPath. | [optional]
**ai_extract_rules** | Option<**std::collections::HashMap<String, String>**> | Field -> description for the AI, e.g. {\"price\": \"product price\"}. | [optional]
**ai_query** | Option<**String**> | Freeform question about the page. | [optional]
**render_js** | Option<**bool**> | Render the page in a browser first. | [optional][default to false]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


