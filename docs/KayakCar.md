# KayakCar

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**id** | **String** |  | 
**name** | **String** |  | 
**class** | Option<**String**> |  | 
**class_code** | Option<**String**> |  | 
**sipp_code** | Option<**String**> | The rental class as an ACRISS code. | 
**price_per_day** | Option<**f64**> |  | 
**total_price** | Option<**f64**> |  | 
**currency** | **String** | The currency of every price, as ISO 4217. | 
**agency** | Option<[**models::KayakNamedCode**](KayakNamedCode.md)> |  | 
**seats** | Option<**i64**> |  | 
**bags** | Option<**i64**> |  | 
**doors** | Option<**i64**> |  | 
**transmission** | Option<**String**> |  | 
**air_conditioning** | Option<**bool**> |  | 
**fuel_type** | Option<**String**> |  | 
**image_url** | Option<**String**> |  | 
**pick_up** | [**models::KayakCarLocation**](KayakCarLocation.md) |  | 
**drop_off** | [**models::KayakCarLocation**](KayakCarLocation.md) |  | 
**offers_count** | **i64** | How many offers there are in all. | 
**offers** | [**Vec<models::KayakCarOffer>**](KayakCarOffer.md) | Where to book it, cheapest first, as many as `max_offers`. | 

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


