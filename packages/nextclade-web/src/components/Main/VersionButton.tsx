import React from 'react'
import styled from 'styled-components'
import { useClick, useDismiss, useInteractions, useRole } from '@floating-ui/react'
import { URL_GITHUB, URL_GITHUB_CHANGELOG } from 'src/constants'
import { getVersionInfo, shortCommitHash } from 'src/helpers/getVersionString'
import { useTranslationSafe } from 'src/helpers/useTranslationSafe'
import { LinkExternal } from 'src/components/Link/LinkExternal'
import { PopoverCard, PopoverFloating, useAnchoredPopover } from 'src/components/Common/Popover'

const VERSION_INFO = getVersionInfo()

/** Version text that opens the version, commit, build, and branch of this app in a popover */
export function VersionButton() {
  const { t } = useTranslationSafe()

  const popover = useAnchoredPopover()
  const click = useClick(popover.context)
  const dismiss = useDismiss(popover.context)
  const role = useRole(popover.context, { role: 'dialog' })
  const { getReferenceProps, getFloatingProps } = useInteractions([click, dismiss, role])

  const { version, commit, build, branch } = VERSION_INFO
  if (!version) {
    return null
  }

  return (
    <>
      <Button ref={popover.refs.setReference} type="button" {...getReferenceProps()}>
        {`v${version}`}
      </Button>
      <PopoverFloating popover={popover} getFloatingProps={getFloatingProps} label={t('Version details')}>
        <Card>
          <Details>
            <dt>{t('Version')}</dt>
            <dd>{version}</dd>
            {commit && (
              <>
                <dt>{t('Commit')}</dt>
                <dd>
                  <LinkExternal href={`${URL_GITHUB}/commit/${commit}`}>{shortCommitHash(commit)}</LinkExternal>
                </dd>
              </>
            )}
            {build && (
              <>
                <dt>{t('Build')}</dt>
                <dd>{build}</dd>
              </>
            )}
            {branch && (
              <>
                <dt>{t('Branch')}</dt>
                <dd>{branch}</dd>
              </>
            )}
          </Details>
          <Actions>
            <LinkExternal href={URL_GITHUB_CHANGELOG}>{t('Release notes')}</LinkExternal>
          </Actions>
        </Card>
      </PopoverFloating>
    </>
  )
}

const Button = styled.button`
  min-height: 24px;
  padding: 0 2px;
  border: 0;
  background: none;
  font-size: 0.85rem;
  line-height: inherit;
  color: ${(props) => props.theme.gray600};
  text-decoration: underline dotted;
  text-underline-offset: 3px;

  &:hover {
    color: ${(props) => props.theme.gray700};
  }

  @media (max-width: 767.98px) {
    font-size: 0.8rem;
  }

  @media (max-width: 576px) {
    font-size: 0.75rem;
  }
`

const Card = styled(PopoverCard)`
  padding: 1rem 1.25rem;
  color: ${(props) => props.theme.gray700};
  white-space: nowrap;
`

const Details = styled.dl`
  display: grid;
  grid-template-columns: auto auto;
  gap: 0.375rem 1rem;
  margin: 0;

  dt {
    font-weight: 400;
    color: ${(props) => props.theme.gray650};
  }

  dd {
    margin: 0;
    font-family: ${(props) => props.theme.font.monospace};
    font-size: 0.875rem;
  }
`

const Actions = styled.div`
  margin-top: 0.75rem;
  font-size: 0.875rem;
`
