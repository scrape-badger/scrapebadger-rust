# WebPreset

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**host** | **String** | The host the preset is for. | 
**mode** | **String** | none: no preset. recommended: your own parameters win over it. enforced: the settings in locked always apply. | 
**locked** | **Vec<String>** | The groups of settings a request cannot change on this host. | 
**preset** | Option<[**models::WebPresetSettings**](WebPresetSettings.md)> | The recommended settings, or null when there is no preset. | 
**rendering** | Option<[**models::WebPresetSettings**](WebPresetSettings.md)> | What a request that renders runs on instead, on a host whose preset is a plain request; null when nothing special is known. | [optional]
**success_rate** | Option<**f64**> | Share of recent requests with this preset that returned the page (0 to 1), or null when there were too few. | 
**requests** | **i64** | How many recent requests success_rate is over; 0 when it is null. | 

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


