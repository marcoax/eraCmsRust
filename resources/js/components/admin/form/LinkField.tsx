// A text input whose label carries the `admin.help.field_link` hint. The hint offers no Article id: the Article's link
// only takes a full URL.
import InputField from './InputField';
import type { FieldProps } from './types';

export default function LinkField(props: FieldProps) {
    return <InputField {...props} />;
}
