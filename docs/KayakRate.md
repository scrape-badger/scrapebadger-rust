# KayakRate

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**provider** | **String** |  | 
**provider_code** | **String** |  | 
**price_per_night** | Option<**f64**> | Price of a night, before taxes. | 
**total_price** | Option<**f64**> |  | 
**freebies** | [**Vec<models::KayakNamedCode>**](KayakNamedCode.md) |  | 
**book_direct** | **bool** | The provider is the airline or the hotel itself. | 
**sign_in_required** | **bool** | SignInRequired: Kayak shows this price to its members only. | 
**booking_url** | Option<**String**> |  | 
**room** | Option<**String**> |  | 
**beds** | [**Vec<models::KayakBed>**](KayakBed.md) |  | 

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


