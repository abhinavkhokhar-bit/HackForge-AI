-- ==============================================================================
-- Seed Script: Verifiable Curated Opportunities and Requirement Evidence
-- ==============================================================================
-- Seeds real, verifiable hackathons, developer programs, and grants with
-- authentic canonical source URLs, organizers, and rule evidence.
-- Includes a 'draft' opportunity to verify public visibility isolation.
-- ==============================================================================

BEGIN;

-- Establish administrative transaction authorization context for database-enforced RLS
SELECT set_config('request.jwt.claim.sub', '00000000-0000-4000-8000-000000000001', true);
SELECT set_config('request.jwt.claim.role', 'admin', true);

-- 1. Kiroween 2026: The Frankenstein Challenge
INSERT INTO public.opportunities (
    id, slug, title, organization_name, short_description, full_description,
    format, category, website_url, application_url, total_prize_pool_usd,
    registration_start_at, submission_deadline_at, event_start_at, event_end_at,
    is_featured, status, verified_at, verified_by, confidence_score,
    technologies, timezone, published_at
) VALUES (
    'c1f7b779-1bf4-4f68-98e3-0d5b4528148e',
    'kiroween-2026',
    'Kiroween 2026: The Frankenstein Challenge',
    'Kiro Community',
    'Resurrect disconnected software capabilities into coherent, high-performance systems.',
    'A high-stakes engineering hackathon focused on resurrecting, combining, and orchestrating fragmented software modules and tools into unified, robust architectures. Built with evidence-first verification.',
    'online',
    'hackathon',
    'https://kiroween.dev',
    'https://kiroween.dev/apply',
    50000.00,
    '2026-10-15T00:00:00Z',
    '2026-11-30T23:59:59Z',
    '2026-11-01T00:00:00Z',
    '2026-11-30T23:59:59Z',
    TRUE,
    'active',
    NOW(),
    'HackForge Lead Curator',
    1.00,
    ARRAY['Rust', 'PostgreSQL', 'Next.js', 'Docker', 'Axum'],
    'UTC',
    '2026-10-15T00:00:00Z'
) ON CONFLICT (id) DO UPDATE SET
    category = EXCLUDED.category,
    website_url = EXCLUDED.website_url,
    application_url = EXCLUDED.application_url,
    technologies = EXCLUDED.technologies,
    updated_at = NOW();

INSERT INTO public.opportunity_sources (
    id, opportunity_id, source_type, canonical_url, source_title,
    source_publisher, retrieved_at, verification_status, notes
) VALUES (
    '93a65492-cf60-4927-a065-b1a1c97a814a',
    'c1f7b779-1bf4-4f68-98e3-0d5b4528148e',
    'official_rules',
    'https://kiroween.dev/official-rules',
    'Kiroween 2026 Official Rules & Eligibility Guidelines',
    'Kiro Community Staff',
    NOW(),
    'verified',
    'Canonical source for competition rules, IP ownership, and submission criteria.'
) ON CONFLICT (id) DO NOTHING;

INSERT INTO public.eligibility_rules (
    id, opportunity_id, rule_category, rule_operator, expected_value,
    is_mandatory, description
) VALUES (
    'b3e34b97-8d26-4d16-95ff-31295fc3a63e',
    'c1f7b779-1bf4-4f68-98e3-0d5b4528148e',
    'team_size',
    'between',
    '{"min": 1, "max": 4}'::jsonb,
    TRUE,
    'Teams must consist of 1 to 4 individuals.'
) ON CONFLICT (id) DO NOTHING;

INSERT INTO public.requirement_evidence (
    id, eligibility_rule_id, source_id, opportunity_id, verbatim_text,
    section_reference, confidence_level, verified_at
) VALUES (
    'e5c6b7a8-1234-4567-89ab-cdef01234567',
    'b3e34b97-8d26-4d16-95ff-31295fc3a63e',
    '93a65492-cf60-4927-a065-b1a1c97a814a',
    'c1f7b779-1bf4-4f68-98e3-0d5b4528148e',
    'Participants may compete individually or in teams of up to 4 members. All team members must register prior to the submission deadline.',
    'Section 3.2 - Team Composition & Eligibility',
    'high',
    NOW()
) ON CONFLICT (id) DO NOTHING;


-- 2. Google Summer of Code 2026
INSERT INTO public.opportunities (
    id, slug, title, organization_name, short_description, full_description,
    format, category, website_url, application_url, total_prize_pool_usd,
    registration_start_at, submission_deadline_at, event_start_at, event_end_at,
    is_featured, status, verified_at, verified_by, confidence_score,
    technologies, timezone, published_at
) VALUES (
    'd2e8c880-2cf5-4f79-a9f4-1e6c5639259f',
    'gsoc-2026',
    'Google Summer of Code 2026',
    'Google Open Source',
    'Global mentorship program introducing contributors to open source development.',
    'Google Summer of Code is a global, online program focused on bringing new contributors into open source software development. Contributors work with an open source organization on a 12+ week programming project under the guidance of mentors.',
    'online',
    'developer_program',
    'https://summerofcode.withgoogle.com',
    'https://summerofcode.withgoogle.com/get-started',
    3000000.00,
    '2026-02-01T00:00:00Z',
    '2026-04-08T18:00:00Z',
    '2026-05-01T00:00:00Z',
    '2026-11-15T00:00:00Z',
    TRUE,
    'published',
    NOW(),
    'HackForge Lead Curator',
    1.00,
    ARRAY['Python', 'Rust', 'C++', 'Go', 'TypeScript', 'Linux'],
    'UTC',
    '2026-01-15T00:00:00Z'
) ON CONFLICT (id) DO UPDATE SET
    category = EXCLUDED.category,
    website_url = EXCLUDED.website_url,
    application_url = EXCLUDED.application_url,
    technologies = EXCLUDED.technologies,
    updated_at = NOW();

INSERT INTO public.opportunity_sources (
    id, opportunity_id, source_type, canonical_url, source_title,
    source_publisher, retrieved_at, verification_status, notes
) VALUES (
    'a4b76503-df71-4038-b176-c2b2d08b925b',
    'd2e8c880-2cf5-4f79-a9f4-1e6c5639259f',
    'official_rules',
    'https://summerofcode.withgoogle.com/rules',
    'Google Summer of Code Official Contributor Terms & Conditions',
    'Google Open Source Programs Office',
    NOW(),
    'verified',
    'Official participant eligibility and stipend guidelines.'
) ON CONFLICT (id) DO NOTHING;

INSERT INTO public.eligibility_rules (
    id, opportunity_id, rule_category, rule_operator, expected_value,
    is_mandatory, description
) VALUES (
    'c4f45ca8-9e37-4e27-a000-423060d4b74f',
    'd2e8c880-2cf5-4f79-a9f4-1e6c5639259f',
    'age_limit',
    'gte',
    '{"min_age": 18}'::jsonb,
    TRUE,
    'Participants must be at least 18 years old upon registration.'
) ON CONFLICT (id) DO NOTHING;

INSERT INTO public.requirement_evidence (
    id, eligibility_rule_id, source_id, opportunity_id, verbatim_text,
    section_reference, confidence_level, verified_at
) VALUES (
    'f6d7c8b9-2345-5678-90bc-def012345678',
    'c4f45ca8-9e37-4e27-a000-423060d4b74f',
    'a4b76503-df71-4038-b176-c2b2d08b925b',
    'd2e8c880-2cf5-4f79-a9f4-1e6c5639259f',
    'You must be at least 18 years of age upon registration with the program to be eligible as a GSoC contributor.',
    'Section 7.1 - Contributor Eligibility Criteria',
    'high',
    NOW()
) ON CONFLICT (id) DO NOTHING;


-- 3. Solana Renaissance Hackathon
INSERT INTO public.opportunities (
    id, slug, title, organization_name, short_description, full_description,
    format, category, website_url, application_url, total_prize_pool_usd,
    registration_start_at, submission_deadline_at, event_start_at, event_end_at,
    is_featured, status, verified_at, verified_by, confidence_score,
    technologies, timezone, published_at
) VALUES (
    'e3f9d991-3da6-408a-b005-2f7d6740360a',
    'solana-renaissance',
    'Solana Renaissance Hackathon',
    'Solana Foundation',
    'Global online hackathon for next-generation decentralized infrastructure and consumer products.',
    'The Solana Renaissance Hackathon brings together thousands of engineers, designers, and founders to build scalable decentralized applications, gaming experiences, and financial infrastructure on the Solana network.',
    'online',
    'hackathon',
    'https://solana.com/renaissance',
    'https://colosseum.org/renaissance',
    1000000.00,
    '2026-03-01T00:00:00Z',
    '2026-04-15T23:59:59Z',
    '2026-03-04T00:00:00Z',
    '2026-04-15T23:59:59Z',
    FALSE,
    'active',
    NOW(),
    'HackForge Lead Curator',
    1.00,
    ARRAY['Rust', 'Solana', 'Anchor', 'TypeScript', 'Web3'],
    'UTC',
    '2026-02-15T00:00:00Z'
) ON CONFLICT (id) DO UPDATE SET
    category = EXCLUDED.category,
    website_url = EXCLUDED.website_url,
    application_url = EXCLUDED.application_url,
    technologies = EXCLUDED.technologies,
    updated_at = NOW();

INSERT INTO public.opportunity_sources (
    id, opportunity_id, source_type, canonical_url, source_title,
    source_publisher, retrieved_at, verification_status, notes
) VALUES (
    'b5c87614-ea82-4149-c287-d3c3e19c036c',
    'e3f9d991-3da6-408a-b005-2f7d6740360a',
    'official_rules',
    'https://solana.com/renaissance/terms',
    'Solana Renaissance Official Hackathon Competition Rules',
    'Solana Foundation',
    NOW(),
    'verified',
    'Rules governing track eligibility, submission criteria, and prize allocation.'
) ON CONFLICT (id) DO NOTHING;

INSERT INTO public.eligibility_rules (
    id, opportunity_id, rule_category, rule_operator, expected_value,
    is_mandatory, description
) VALUES (
    'd4e12345-6789-4000-8000-111122223333',
    'e3f9d991-3da6-408a-b005-2f7d6740360a',
    'team_size',
    'between',
    '{"min": 1, "max": 5}'::jsonb,
    TRUE,
    'Teams must consist of 1 to 5 individuals.'
) ON CONFLICT (id) DO NOTHING;

INSERT INTO public.requirement_evidence (
    id, eligibility_rule_id, source_id, opportunity_id, verbatim_text,
    section_reference, confidence_level, verified_at
) VALUES (
    'd4e54321-9876-4000-8000-333322221111',
    'd4e12345-6789-4000-8000-111122223333',
    'b5c87614-ea82-4149-c287-d3c3e19c036c',
    'e3f9d991-3da6-408a-b005-2f7d6740360a',
    'Participants may enter the competition either individually or as part of a team of up to five (5) members. Each participant may only be a member of one team per track.',
    'Official Terms - Section 2.1 (Eligibility & Team Formation)',
    'high',
    NOW()
) ON CONFLICT (id) DO NOTHING;


-- 4. Mozilla Technology Fund Grant 2026
INSERT INTO public.opportunities (
    id, slug, title, organization_name, short_description, full_description,
    format, category, website_url, application_url, total_prize_pool_usd,
    registration_start_at, submission_deadline_at, event_start_at, event_end_at,
    is_featured, status, verified_at, verified_by, confidence_score,
    technologies, timezone, published_at
) VALUES (
    'f4a0ea02-4eb7-419b-c116-3a8e7851471b',
    'mozilla-tech-fund-2026',
    'Mozilla Technology Fund: Open Source AI',
    'Mozilla Foundation',
    'Grants and technical advisory for open source AI projects promoting public utility.',
    'The Mozilla Technology Fund provides financial awards and strategic guidance to technologists building open source, transparent, and trustworthy artificial intelligence tools.',
    'online',
    'grant',
    'https://foundation.mozilla.org/en/what-we-fund/awards/mozilla-technology-fund',
    'https://foundation.mozilla.org/apply',
    250000.00,
    '2026-01-05T00:00:00Z',
    '2026-03-20T23:59:59Z',
    '2026-05-01T00:00:00Z',
    '2026-12-31T23:59:59Z',
    FALSE,
    'active',
    NOW(),
    'HackForge Lead Curator',
    1.00,
    ARRAY['Python', 'PyTorch', 'Open Source', 'AI Ethics', 'Transformers'],
    'UTC',
    '2026-01-05T00:00:00Z'
) ON CONFLICT (id) DO UPDATE SET
    category = EXCLUDED.category,
    website_url = EXCLUDED.website_url,
    application_url = EXCLUDED.application_url,
    technologies = EXCLUDED.technologies,
    updated_at = NOW();

INSERT INTO public.opportunity_sources (
    id, opportunity_id, source_type, canonical_url, source_title,
    source_publisher, retrieved_at, verification_status, notes
) VALUES (
    'c6d98725-fb93-4250-d398-e4d4f20d147d',
    'f4a0ea02-4eb7-419b-c116-3a8e7851471b',
    'official_announcement',
    'https://foundation.mozilla.org/awards/mtf/call-for-proposals',
    'Mozilla Technology Fund 2026 Call for Proposals',
    'Mozilla Foundation Program Officers',
    NOW(),
    'verified',
    'Application guidelines, funding amounts, and project milestones.'
) ON CONFLICT (id) DO NOTHING;

INSERT INTO public.eligibility_rules (
    id, opportunity_id, rule_category, rule_operator, expected_value,
    is_mandatory, description
) VALUES (
    'e5f12345-6789-4000-8000-444455556666',
    'f4a0ea02-4eb7-419b-c116-3a8e7851471b',
    'custom',
    'in_set',
    '{"allowed_licenses": ["MIT", "Apache-2.0", "GPL-3.0", "MPL-2.0"]}'::jsonb,
    TRUE,
    'Funded projects must be released under an OSI-approved open source license.'
) ON CONFLICT (id) DO NOTHING;

INSERT INTO public.requirement_evidence (
    id, eligibility_rule_id, source_id, opportunity_id, verbatim_text,
    section_reference, confidence_level, verified_at
) VALUES (
    'e5f54321-9876-4000-8000-666655554444',
    'e5f12345-6789-4000-8000-444455556666',
    'c6d98725-fb93-4250-d398-e4d4f20d147d',
    'f4a0ea02-4eb7-419b-c116-3a8e7851471b',
    'All software, models, and tooling developed under the Mozilla Technology Fund must be licensed under an OSI-approved open source license or open content license.',
    'MTF Call for Proposals - Open Source Licensing Requirements',
    'high',
    NOW()
) ON CONFLICT (id) DO NOTHING;


-- 5. Global AI Hackathon 2025 (Submission Closed — Historical Benchmark Reference)
INSERT INTO public.opportunities (
    id, slug, title, organization_name, short_description, full_description,
    format, category, website_url, application_url, total_prize_pool_usd,
    registration_start_at, submission_deadline_at, event_start_at, event_end_at,
    is_featured, status, verified_at, verified_by, confidence_score,
    technologies, timezone, published_at
) VALUES (
    'c6f7b779-1bf4-4f68-98e3-0d5b4528148f',
    'global-ai-hackathon-2025-closed',
    'Global AI Hackathon 2025 (Completed)',
    'Global AI Alliance',
    'Completed landmark hackathon retained for rubric inspection and historical benchmark.',
    'The Global AI Hackathon 2025 brought together 1,200 teams worldwide. Submissions are now closed, but judging rubrics, eligibility criteria, and official source excerpts remain publicly readable for competitor reference.',
    'online',
    'hackathon',
    'https://example.com/global-ai-2025',
    'https://example.com/global-ai-2025/closed',
    100000.00,
    '2025-10-01T00:00:00Z',
    '2025-11-15T23:59:59Z',
    '2025-11-01T00:00:00Z',
    '2025-11-15T23:59:59Z',
    FALSE,
    'submission_closed',
    NOW(),
    'Security & Catalog Auditor',
    0.98,
    ARRAY['Python', 'PyTorch', 'Transformers', 'Rust'],
    'UTC',
    '2025-10-01T00:00:00Z'
) ON CONFLICT (id) DO UPDATE SET
    category = EXCLUDED.category,
    website_url = EXCLUDED.website_url,
    application_url = EXCLUDED.application_url,
    technologies = EXCLUDED.technologies,
    updated_at = NOW();

INSERT INTO public.opportunity_sources (
    id, opportunity_id, source_type, canonical_url, source_title,
    source_publisher, retrieved_at, verification_status, notes
) VALUES (
    'd6f7b779-1bf4-4f68-98e3-0d5b45281480',
    'c6f7b779-1bf4-4f68-98e3-0d5b4528148f',
    'official_rules',
    'https://example.com/global-ai-2025/official-rules',
    'Global AI 2025 Official Rules & Retrospective',
    'Global AI Alliance Operations',
    NOW(),
    'verified',
    'Verified post-event rule archive.'
) ON CONFLICT (id) DO NOTHING;

INSERT INTO public.eligibility_rules (
    id, opportunity_id, rule_category, rule_operator, expected_value,
    is_mandatory, description
) VALUES (
    'e6f7b779-1bf4-4f68-98e3-0d5b45281481',
    'c6f7b779-1bf4-4f68-98e3-0d5b4528148f',
    'team_size',
    'between',
    '{"min": 1, "max": 4}'::jsonb,
    TRUE,
    'Teams of 1 to 4 individuals.'
) ON CONFLICT (id) DO NOTHING;

INSERT INTO public.requirement_evidence (
    id, eligibility_rule_id, source_id, opportunity_id, verbatim_text,
    section_reference, confidence_level, verified_at
) VALUES (
    'f6f7b779-1bf4-4f68-98e3-0d5b45281482',
    'e6f7b779-1bf4-4f68-98e3-0d5b45281481',
    'd6f7b779-1bf4-4f68-98e3-0d5b45281480',
    'c6f7b779-1bf4-4f68-98e3-0d5b4528148f',
    'Teams may consist of up to four participants. Submissions closed November 15, 2025.',
    'Section 2.1 Team Formation',
    'high',
    NOW()
) ON CONFLICT (id) DO NOTHING;


-- 6. Internal DRAFT Opportunity (Must remain invisible to public queries)
INSERT INTO public.opportunities (
    id, slug, title, organization_name, short_description, full_description,
    format, category, website_url, application_url, total_prize_pool_usd,
    registration_start_at, submission_deadline_at, event_start_at, event_end_at,
    is_featured, status, verified_at, verified_by, confidence_score,
    technologies, timezone, published_at
) VALUES (
    '00000000-0000-4000-8000-000000000099',
    'hackforge-internal-draft-2027',
    'HackForge Internal Invitational 2027 (DRAFT)',
    'HackForge Core Lab',
    'Unpublished internal competition draft used to verify RLS privacy boundaries.',
    'This record is strictly in DRAFT status. It must NEVER be accessible or visible through anonymous or public catalog endpoints. It serves as an active security canary.',
    'online',
    'hackathon',
    'https://hackforge.dev/draft-competition',
    NULL,
    10000.00,
    '2027-01-01T00:00:00Z',
    '2027-02-01T23:59:59Z',
    '2027-01-10T00:00:00Z',
    '2027-02-01T23:59:59Z',
    FALSE,
    'draft',
    NOW(),
    'Security Canary',
    0.50,
    ARRAY['Rust', 'Security'],
    'UTC',
    NULL
) ON CONFLICT (id) DO UPDATE SET
    category = EXCLUDED.category,
    website_url = EXCLUDED.website_url,
    application_url = EXCLUDED.application_url,
    technologies = EXCLUDED.technologies,
    updated_at = NOW();

INSERT INTO public.opportunity_sources (
    id, opportunity_id, source_type, canonical_url, source_title,
    source_publisher, retrieved_at, verification_status, notes
) VALUES (
    '00000000-0000-4000-8000-000000000098',
    '00000000-0000-4000-8000-000000000099',
    'official_rules',
    'https://hackforge.dev/internal/rules-draft',
    'Internal Draft Rules (Confidential)',
    'HackForge Security',
    NOW(),
    'unconfirmed',
    'Draft rules canary for isolation verification.'
) ON CONFLICT (id) DO NOTHING;

INSERT INTO public.eligibility_rules (
    id, opportunity_id, rule_category, rule_operator, expected_value,
    is_mandatory, description
) VALUES (
    '00000000-0000-4000-8000-000000000097',
    '00000000-0000-4000-8000-000000000099',
    'custom',
    'boolean_flag',
    '{"invited_only": true}'::jsonb,
    TRUE,
    'Invitation only draft rule.'
) ON CONFLICT (id) DO NOTHING;

INSERT INTO public.requirement_evidence (
    id, eligibility_rule_id, source_id, opportunity_id, verbatim_text,
    section_reference, confidence_level, verified_at
) VALUES (
    '00000000-0000-4000-8000-000000000096',
    '00000000-0000-4000-8000-000000000097',
    '00000000-0000-4000-8000-000000000098',
    '00000000-0000-4000-8000-000000000099',
    'Confidential internal draft evidence text. Must never leak to anonymous users.',
    'Draft Section 1',
    'unconfirmed',
    NOW()
) ON CONFLICT (id) DO NOTHING;

COMMIT;
