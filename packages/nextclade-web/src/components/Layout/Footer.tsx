import React, { ReactNode } from 'react'
import styled from 'styled-components'
import { useTranslationSafe as useTranslation } from 'src/helpers/useTranslationSafe'
import { PROJECT_NAME, COMPANY_NAME } from 'src/constants'
import { getCopyrightYearRange } from 'src/helpers/getCopyrightYearRange'
import { LinkExternal } from 'src/components/Link/LinkExternal'
import LogoUnibas from 'src/assets/img/partner_unibas.svg'
import logoFredHutch from 'src/assets/img/partner_fred_hutch.png'
import logoNih from 'src/assets/img/partner_nih.jpg'
import logoGatesFoundation from 'src/assets/img/partner_gates_foundation.png'
import logoSib from 'src/assets/img/partner_sib.png'
import logoOpenSciencePrize from 'src/assets/img/partner_open_science_prize.png'
import logoBiozentrum from 'src/assets/img/partner_biozentrum.png'

const URL_NEXTSTRAIN = 'https://nextstrain.org'
const URL_SIB_PORTFOLIO = 'https://www.sib.swiss/activities/open-software-and-databases'
const URL_PATHOGEN_DATA_NETWORK = 'https://pathogendatanetwork.org/'

/** The supporters of Nextstrain, in the order and at the widths of the nextstrain.org footer */
const PARTNERS: Partner[] = [
  {
    name: 'Fred Hutch Cancer Center',
    url: 'https://www.fredhutch.org',
    logo: <img src={logoFredHutch.src} width={90} alt="" />,
  },
  { name: 'University of Basel', url: 'https://www.unibas.ch', logo: <LogoUnibas width={110} aria-hidden /> },
  {
    name: 'National Institutes of Health',
    url: 'https://www.nih.gov',
    logo: <img src={logoNih.src} width={60} alt="" />,
  },
  {
    name: 'Bill & Melinda Gates Foundation',
    url: 'https://www.gatesfoundation.org',
    logo: <img src={logoGatesFoundation.src} width={130} alt="" />,
  },
  {
    name: 'SIB Swiss Institute of Bioinformatics',
    url: 'https://www.sib.swiss',
    logo: <img src={logoSib.src} width={80} alt="" />,
  },
  {
    name: 'Open Science Prize',
    url: 'https://www.nih.gov/news-events/news-releases/open-science-prize-announces-epidemic-tracking-tool-grand-prize-winner',
    logo: <img src={logoOpenSciencePrize.src} width={100} alt="" />,
  },
  {
    name: 'Biozentrum, University of Basel',
    url: 'https://www.biozentrum.unibas.ch',
    logo: <img src={logoBiozentrum.src} width={115} alt="" />,
  },
]

/**
 * Page footer in the layout of the nextstrain.org footer: Nextstrain and its supporters, the statement of SIB about
 * its portfolio of resources, the NIH grant, and the copyright. A page places it as the last child of its scrolling
 * column, which must be a flex column: the footer then sits on the bottom edge of a short page and after the content
 * of a long one.
 */
export function Footer() {
  const { t } = useTranslation()

  return (
    <Container>
      <Inner>
        <Text>
          {t('{{PROJECT_NAME}} is part of', { PROJECT_NAME })}{' '}
          <LinkExternal href={URL_NEXTSTRAIN}>{'Nextstrain'}</LinkExternal>
          {t(', which is supported by')}
        </Text>

        <Logos aria-label={t('Supporters of Nextstrain')}>
          {PARTNERS.map(({ name, url, logo }) => (
            <li key={name}>
              <LogoLink href={url} aria-label={name}>
                {logo}
              </LogoLink>
            </li>
          ))}
        </Logos>

        <Text>
          {t('{{PROJECT_NAME}} is part of', { PROJECT_NAME })}{' '}
          <LinkExternal href={URL_SIB_PORTFOLIO}>{t("SIB's portfolio")}</LinkExternal>{' '}
          {t('of open databases and software tools')}
        </Text>

        <TextNarrow>
          {t(
            'This resource is supported in part by the National Institute Of Allergy And Infectious Diseases of the National Institutes of Health under grant n\u00B0',
          )}{' '}
          <LinkExternal href={URL_PATHOGEN_DATA_NETWORK}>{'U24AI183840 - Pathogen Data Network'}</LinkExternal>
          {'.'}
        </TextNarrow>

        <Text>
          {t('{{PROJECT_NAME}} (c) {{copyrightYearRange}} {{COMPANY_NAME}}', {
            PROJECT_NAME,
            copyrightYearRange: getCopyrightYearRange(),
            COMPANY_NAME,
          })}
        </Text>
      </Inner>
    </Container>
  )
}

interface Partner {
  name: string
  url: string
  logo: ReactNode
}

const Container = styled.footer`
  flex: none;
  width: 100%;
  margin-top: auto;
  color: ${(props) => props.theme.gray650};
`

const Inner = styled.div`
  max-width: 1170px;
  margin: 0 auto;
  padding: 0 15px 20px;
  text-align: center;

  &::before {
    content: '';
    display: block;
    margin: 30px 0 10px;
    border-bottom: 1px solid ${(props) => props.theme.gray300};
  }
`

/** One text size for every line of the footer, the size of the nextstrain.org footer */
const Text = styled.p`
  margin: 16px auto 0;
  font-size: 0.75rem;
  line-height: 1.4;
  text-wrap: balance;
`

const TextNarrow = styled(Text)`
  max-width: 720px;
`

const Logos = styled.ul`
  display: flex;
  flex-wrap: wrap;
  justify-content: space-around;
  margin: 0;
  padding: 10px 0 0;
  list-style: none;

  li {
    display: flex;
    flex: 0 1 auto;
    min-width: 120px;
    margin: 10px auto;
  }

  img,
  svg {
    display: block;
    height: auto;
    max-width: 100%;
  }
`

const LogoLink = styled(LinkExternal)`
  display: flex;
  align-items: center;
  justify-content: center;
  width: 100%;
  min-height: 75px;
`
