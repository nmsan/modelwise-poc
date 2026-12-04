Feature: Shortlisting talents against a role

  As a caster
  I want to add the talents I like to the role I am casting
  So that each role carries its own shortlist

  Scenario: A talent is added to the role being cast
    Given a caster casting a lead role
    When the caster shortlists talent 7
    Then talent 7 is on the lead role's shortlist

  Scenario: A talent is taken off the shortlist by shortlisting again
    Given a caster casting a lead role
    And the caster shortlists talent 7
    When the caster shortlists talent 7
    Then talent 7 is not on the lead role's shortlist

  Scenario: Each role keeps its own shortlist
    Given a caster casting a lead role
    And the caster shortlists talent 7
    When the caster switches to the supporting role
    Then talent 7 is not on the supporting role's shortlist
    And the lead role still counts 1 talent

  Scenario: A shortlist from an earlier visit is restored
    Given a caster whose lead role already holds talent 7
    Then talent 7 is on the lead role's shortlist

  Scenario: Every change is saved for the next visit
    Given a caster casting a lead role
    When the caster shortlists talent 7
    Then the saved lead shortlist holds talent 7
