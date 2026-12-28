# ScreenshotRequest

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**url** | **String** | The page to fetch. | 
**wait_for** | Option<**String**> | CSS selector to wait for before capturing (browser render). | [optional]
**country** | Option<**String**> | Proxy exit country (ISO code). | [optional]
**proxy_tier** | Option<**String**> | Proxy pool: simple, premium or ultra. | [optional][default to Simple]
**full_page** | Option<**bool**> | Capture the whole scrollable page instead of the viewport. | [optional][default to false]
**width** | Option<**i64**> | Viewport width in pixels. | [optional]
**height** | Option<**i64**> | Viewport height in pixels. | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


