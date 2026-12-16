import React from 'react'
import { TeamCredits } from 'src/components/About/TeamCredits'
import styled from 'styled-components'
import { Layout } from 'src/components/Layout/Layout'
import { Footer } from 'src/components/Layout/Footer'
import { useTranslationSafe } from 'src/helpers/useTranslationSafe'

import AboutContent from './AboutContent.mdx'

export function AboutPage() {
  const { t } = useTranslationSafe()

  return (
    <Layout>
      <Container>
        <ContentWrapper>
          <Main>
            <H3>{t('About')}</H3>

            <AboutContent />

            <TeamCredits />
          </Main>
        </ContentWrapper>
        <Footer />
      </Container>
    </Layout>
  )
}

const Container = styled.div`
  margin: 0 auto;
  padding: 0.8rem 0 0;
  display: flex;
  flex: 1;
  flex-direction: column;
  height: 100%;
  overflow: auto;
`

/** Keeps its full height above the footer, so that the content does not turn into a second scroll area */
const ContentWrapper = styled.div`
  display: flex;
  flex: 0 0 auto;
  flex-direction: column;
  width: 100%;
  max-width: ${(props) => props.theme.containerMaxWidths.lg};
  margin: 0 auto;
  padding: 0 15px;
`

const H3 = styled.h3`
  display: flex;
  flex: 0;
  margin: auto;
  margin-top: 10px;
  margin-bottom: 3px;
`

const Main = styled.main`
  display: flex;
  flex: 1;
  flex-direction: column;
  overflow: auto;
`
