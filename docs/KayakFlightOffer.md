# KayakFlightOffer

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**provider** | **String** |  | 
**provider_code** | **String** |  | 
**price** | **f64** |  | 
**total_price** | Option<**f64**> | Price for all travelers. | 
**cabin** | Option<**String**> |  | 
**carry_on_bag** | [**models::KayakBagAllowance**](KayakBagAllowance.md) |  | 
**checked_bag** | [**models::KayakBagAllowance**](KayakBagAllowance.md) |  | 
**changes** | **String** | Included, fee, not_allowed or unknown. | 
**free_cancellation** | **bool** |  | 
**book_direct** | **bool** | The provider is the airline or the hotel itself. | 
**seats_remaining** | Option<**i64**> |  | 
**separate_tickets** | **bool** | The offer is several tickets. | 
**booking_url** | Option<**String**> |  | 

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


