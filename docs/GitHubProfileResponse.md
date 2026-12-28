# GitHubProfileResponse

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**profile** | [**models::GitHubProfile**](GitHubProfile.md) |  | 
**pinned_repositories** | Option<[**Vec<models::GitHubRepository>**](GitHubRepository.md)> |  | [optional]
**popular_repositories** | Option<[**Vec<models::GitHubRepository>**](GitHubRepository.md)> |  | [optional]
**readme** | Option<[**models::GitHubReadme**](GitHubReadme.md)> |  | [optional]
**organizations** | Option<[**Vec<models::GitHubAccountPreview>**](GitHubAccountPreview.md)> |  | [optional]
**sponsors** | Option<[**Vec<models::GitHubAccountPreview>**](GitHubAccountPreview.md)> |  | [optional]
**sponsoring** | Option<[**Vec<models::GitHubAccountPreview>**](GitHubAccountPreview.md)> |  | [optional]
**additional_sponsors_count** | Option<**i64**> |  | [optional]
**additional_sponsoring_count** | Option<**i64**> |  | [optional]
**achievements** | Option<[**Vec<models::GitHubAchievement>**](GitHubAchievement.md)> |  | [optional]
**highlights** | Option<[**Vec<models::GitHubTextLink>**](GitHubTextLink.md)> |  | [optional]
**contributions** | Option<[**models::GitHubContributions**](GitHubContributions.md)> | Public user overview only; omitted for organizations and other tabs. | [optional]
**repositories** | Option<[**Vec<models::GitHubRepository>**](GitHubRepository.md)> |  | [optional]
**starred_repositories** | Option<[**Vec<models::GitHubRepository>**](GitHubRepository.md)> |  | [optional]
**star_lists** | Option<[**Vec<models::GitHubNamedLink>**](GitHubNamedLink.md)> |  | [optional]
**pagination** | Option<[**models::GitHubPagination**](GitHubPagination.md)> |  | [optional]
**top_languages** | Option<[**Vec<models::GitHubLanguage>**](GitHubLanguage.md)> |  | [optional]
**topics** | Option<**Vec<String>**> |  | [optional]
**people** | Option<[**Vec<models::GitHubAccountPreview>**](GitHubAccountPreview.md)> |  | [optional]
**verified_domains** | Option<**Vec<String>**> |  | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


