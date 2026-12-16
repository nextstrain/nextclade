import React, { MouseEvent, PropsWithChildren, useCallback } from 'react'
import { Button as ButtonBase, ButtonProps, CardBody } from 'reactstrap'
import styled, { useTheme } from 'styled-components'
import { FaInfo as InfoIcon } from 'react-icons/fa6'
import { useInteractions, useFocus, useDismiss, useRole } from '@floating-ui/react'
import { useTranslationSafe } from 'src/helpers/useTranslationSafe'
import { PopoverCard, PopoverFloating, useAnchoredPopover } from 'src/components/Common/Popover'

export interface InfoButtonProps extends Omit<ButtonProps, 'size'> {
  size?: number
}

export function InfoButton({ size = 20, children, ...restProps }: PropsWithChildren<InfoButtonProps>) {
  const { t } = useTranslationSafe()
  const theme = useTheme()

  const popover = useAnchoredPopover()
  const { toggle, refs, context } = popover
  const dismiss = useDismiss(context)
  const focus = useFocus(context)
  const role = useRole(context)
  const { getReferenceProps, getFloatingProps } = useInteractions([focus, dismiss, role])

  const onClick = useCallback(
    (e: MouseEvent<HTMLElement>) => {
      toggle()
      e.stopPropagation()
    },
    [toggle],
  )

  return (
    <>
      <Button
        innerRef={refs.setReference} // NOTE: using `innerRef` to pass ref to `reactstrap` component underneath.
        as={ButtonBase} // NOTE: this works with styled-components v5, but "as" prop is removed in v6.
        title={t('Click to get help information')}
        $size={size}
        {...getReferenceProps({ onClick })}
        {...restProps}
      >
        <Icon color={theme.primary} size={size * 0.66} />
      </Button>
      <PopoverFloating popover={popover} getFloatingProps={getFloatingProps}>
        <Card>
          <CardBody>{children}</CardBody>
        </Card>
      </PopoverFloating>
    </>
  )
}

const Card = styled(PopoverCard)`
  width: 500px;
`

const Button = styled.button<{ $size?: number }>`
  display: inline-flex;
  width: ${(props) => props.$size}px;
  height: ${(props) => props.$size}px;
  border-radius: ${(props) => props.$size}px;
  padding: 0 !important;
  margin: auto 0.5rem;
`

const Icon = styled(InfoIcon)`
  padding: 0 !important;
  margin: auto !important;
`
