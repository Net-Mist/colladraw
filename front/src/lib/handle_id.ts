// see the `Handles` section of the Readme for explanation of this file

export enum HandleDataType {
  Image = 'image',
  Text = 'text',
  Video = 'video',
  BinaryMask = 'binary_mask',
  DepthMap = 'depth_map',
}


export function get_dtypes(
  handle_id: string,
): HandleDataType[] {
  // `id` follows the pattern `{data_name1}={data_type1}&{data_name2}={data_type2}&...&{node_id}`.
  return handle_id.split('&').slice(0, -1).map((item) => item.split('=')[1] as HandleDataType);
}

function dtype_to_color(
  dtype: HandleDataType,
): string {
  switch (dtype) {
    case HandleDataType.Image:
      return 'green';
    case HandleDataType.Text:
      return 'blue';
    case HandleDataType.Video:
      return 'red';
    case HandleDataType.BinaryMask:
      return 'purple';
    case HandleDataType.DepthMap:
      return 'orange';
    default:
      return 'gray'; // fallback color
  }
}

export function get_colors(
  handle_id: string,
): string[] {
  const dtypes = get_dtypes(handle_id);
  return dtypes.map(dtype_to_color);
}

export function get_css_colors(
  handle_id: string,
): string {
  const colors = get_colors(handle_id);
  let bg_color;
  if (colors.length === 0) {
    throw new Error(`No colors found for target handle with id: ${handle_id}`);
  } else if (colors.length > 1) {
    // the background will be a gradient
    bg_color = `linear-gradient(to right, ${colors.join(', ')})`;
  } else {
    bg_color = colors[0];
  }

  return bg_color;
}

export function get_source_color(
  handle_id: string,
): string {
  // only usefull for source handles, where we expect only one color
  const colors = get_colors(handle_id);
  if (colors.length === 0) {
    throw new Error(`No colors found for handle with id: ${handle_id}`);
  } else if (colors.length > 1) {
    throw new Error(`Multiple colors found for source handle with id: ${handle_id}`);
  } else {
    return colors[0];
  }
}

export function get_source_dtype(
  handle_id: string,
): HandleDataType {
  // only usefull for source handles, where we expect only one dtype
  const dtypes = get_dtypes(handle_id);

  if (dtypes.length === 0) {
    throw new Error(`No dtypes found for handle with id: ${handle_id}`);
  } else if (dtypes.length > 1) {
    throw new Error(`Multiple dtypes found for source handle with id: ${handle_id}`);
  } else {
    return dtypes[0] as HandleDataType;
  }
}