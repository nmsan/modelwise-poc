Feature: Searching the roster for a brief

  As a caster
  I want the facts in my brief to filter and the rest to rank
  So that I see every talent worth considering, best match first

  Scenario: A description is only searched when the caster asks for it
    Given nothing has been searched yet
    When the caster describes "edgy brunette for swimwear"
    Then no search has been submitted

  Scenario: Running the search submits the description as written
    Given nothing has been searched yet
    When the caster describes "edgy brunette for swimwear"
    And the caster runs the search
    Then the search submitted reads "edgy brunette for swimwear"

  Scenario: An example brief is searched as soon as it is chosen
    Given nothing has been searched yet
    When the caster picks the example "someone who looks like a surfer"
    Then the search submitted reads "someone who looks like a surfer"

  Scenario: A filter is applied without retyping the description
    Given the caster has searched for "edgy brunette for swimwear"
    When the caster filters to female
    Then the search submitted reads "edgy brunette for swimwear"
    And the search submitted is limited to female

  Scenario: Widening drops every filter and keeps the description
    Given the caster has searched for "edgy brunette for swimwear"
    And the caster filters to female
    When the caster widens the search
    Then the search submitted reads "edgy brunette for swimwear"
    And the search submitted has no filters

  Scenario: A relaxation offered on an empty result is applied to the filters
    Given the caster has searched for "edgy brunette for swimwear"
    And the caster filters to female
    When the caster accepts the suggestion to search any gender
    Then the search submitted has no filters

  Scenario: Widening the age range selects every band inside it
    Given nothing has been searched yet
    When the caster accepts the suggestion to widen the age range to 16-54
    Then the age bands searched are "18-24, 25-34, 35-44, 45-54"

  Scenario: A question asked of Wise becomes the search
    Given the caster has searched for "edgy brunette for swimwear"
    When the caster asks Wise for "a warm commercial look"
    Then the search submitted reads "a warm commercial look"

  Scenario: The page reports that it is searching until results arrive
    Given nothing has been searched yet
    And the roster answers slowly
    When the caster picks the example "someone who looks like a surfer"
    Then the page reports that it is searching
    When the roster answers
    Then the page no longer reports that it is searching
