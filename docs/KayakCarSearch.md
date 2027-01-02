# KayakCarSearch

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**market** | **String** | The country site asked. | 
**currency** | **String** | The currency of every price, as ISO 4217. | 
**pick_up** | [**models::KayakPlaceRef**](KayakPlaceRef.md) |  | 
**drop_off** | [**models::KayakPlaceRef**](KayakPlaceRef.md) |  | 
**pick_up_at** | **String** |  | 
**drop_off_at** | **String** |  | 
**days** | **i64** | Days of the rental. | 
**complete** | **bool** |  | 
**total_results** | **i64** | Results of the search before filters. | 
**filtered_results** | **i64** | Results left by the filters. | 
**page** | **i64** | The page, from 1. | 
**limit** | **i64** |  | 
**cars** | [**Vec<models::KayakCar>**](KayakCar.md) |  | 
**filters** | [**models::KayakCarFilters**](KayakCarFilters.md) | The values each filter can take in this search, with how many results have them and the lowest price. | 
**url** | **String** | The same page on Kayak. | 

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


